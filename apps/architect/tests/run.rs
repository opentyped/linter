//! The program, run on a repository of its own, with an endpoint on this machine that answers what a model would.

use std::{
    collections::BTreeMap,
    fs::{create_dir_all, read_to_string, remove_dir_all, write},
    os::unix::fs::symlink,
    path::{Path, PathBuf},
    process::Command,
    sync::{
        Arc, Mutex, PoisonError,
        atomic::{AtomicUsize, Ordering},
    },
};

use anyhow::{Context as _, Result};
use git2::Repository;
use serde_json::{Value, json};
use tiny_http::{Header, Response, Server};

/// What it was asked, each time.
type Asked = Arc<Mutex<Vec<(Option<String>, Value)>>>;

/// An endpoint where `says` makes the answer to what was said, how often it was asked by the same before it.
struct Model {
    url: String,
    asked: Asked,
    server: Arc<Server>,
}

impl Model {
    fn start(says: fn(&str, usize) -> Value) -> Result<Self> {
        let server = Server::http("127.0.0.1:0").map_err(|error| anyhow::anyhow!(error))?;
        let server = Arc::new(server);
        let port = server.server_addr().to_ip().context("no port")?.port();
        let asked = Asked::default();
        let (own, kept) = (Arc::clone(&server), Arc::clone(&asked));
        rayon::spawn(move || {
            let mut times: BTreeMap<String, usize> = BTreeMap::new();
            for mut request in own.incoming_requests() {
                let said: Value = serde_json::from_reader(request.as_reader()).unwrap_or_default();
                let key = request.headers().iter().find(|it| it.field.equiv("Authorization"));
                let key = key.map(|key| key.value.to_string());
                let who = said["messages"][0]["content"].as_str().unwrap_or_default();
                let who = who.lines().next().unwrap_or_default().to_owned();
                let asked_for = said["messages"][1]["content"].as_str().unwrap_or_default();
                let times = times.entry(format!("{who}{asked_for}")).or_default();
                let answer = says(&who, *times);
                *times += 1;
                kept.lock().unwrap_or_else(PoisonError::into_inner).push((key, said));
                let status = answer["status"].as_u64().unwrap_or(200);
                let mut response = Response::from_string(answer.to_string());
                response = response.with_status_code(u16::try_from(status).unwrap_or(500));
                if let Ok(after) = Header::from_bytes("Retry-After", "0") {
                    response.add_header(after);
                }
                drop(request.respond(response));
            }
        });
        Ok(Self { url: format!("http://127.0.0.1:{port}/v1"), asked, server })
    }

    fn asked(&self) -> Vec<(Option<String>, Value)> {
        self.asked.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }
}

impl Drop for Model {
    fn drop(&mut self) {
        self.server.unblock();
    }
}

fn says(text: &str) -> Value {
    let message = json!({ "role": "assistant", "content": text });
    json!({ "choices": [{ "message": message, "finish_reason": "stop" }], "usage": { "total_tokens": 10 } })
}

fn calls(all: &[(&str, Value)]) -> Value {
    let call = |(at, (name, given)): (usize, &(&str, Value))| json!({ "id": format!("call_{at}"), "type": "function", "function": { "name": name, "arguments": given.to_string() } });
    let all: Vec<Value> = all.iter().enumerate().map(call).collect();
    // What is not known here has to be sent back as it was.
    let message =
        json!({ "role": "assistant", "content": null, "reasoning": "hm", "tool_calls": all });
    json!({ "choices": [{ "message": message, "finish_reason": "tool_calls" }], "usage": { "total_tokens": 100 } })
}

fn made(name: &str) -> Result<PathBuf> {
    let place = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    if place.exists() {
        remove_dir_all(&place)?;
    }
    create_dir_all(place.join("arch"))?;
    Repository::init(&place)?;
    for (path, text) in [
        ("bank/a.py", "def save(amount):\n    return amount\n\n\ndef pay():\n    return save(1)\n"),
        ("shop/b.py", "def sell():\n    return 1\n"),
    ] {
        let path = place.join(path);
        create_dir_all(path.parent().context("no directory")?)?;
        write(path, text)?;
    }
    // A place for an index.
    write(place.join("arch/arch.db"), "")?;
    Ok(place)
}

fn run(place: &Path, words: &[&str]) -> Result<(Option<i32>, String)> {
    let mut program = Command::new(env!("CARGO_BIN_EXE_architect"));
    let output = program.env("THE_KEY", "secret").arg("-C").arg(place).args(words).output()?;
    let says = [output.stdout, output.stderr].concat();
    Ok((output.status.code(), String::from_utf8(says)?))
}

fn work(place: &Path, model: &Model, name: &str, more: &[&str]) -> Result<(Option<i32>, String)> {
    let words = ["run", name, "--model", "some/model", "--url", &model.url, "--key", "THE_KEY"];
    run(place, &[&words, more].concat())
}

/// What it says of a piece of code is known to whoever asks for that code.
#[test]
fn what_is_found_is_noted() -> Result<()> {
    let place = made("noted")?;
    let model = Model::start(|_, times| match times {
        0 => json!({ "status": 429, "error": { "message": "too many" } }),
        1 => calls(&[
            ("show", json!({ "name": "bank/a.py:save" })),
            ("note", json!({ "name": "bank/a.py:save", "text": "does nothing", "by": "somebody" })),
        ]),
        2 => calls(&[("write", json!({ "path": "bank/a.py", "text": "" }))]),
        _ => says("one could go"),
    })?;
    let (code, said) = work(&place, &model, "slop", &[])?;
    assert_eq!(code, Some(0), "{said}");
    // One piece of work for each part, and the arch directory has none.
    assert!(said.contains("2 pieces of work, 0 not done, 420 tokens; 2 notes"), "{said}");
    assert!(said.contains("## slop of bank (3 answers, 210 tokens)\none could go"), "{said}");
    let asked = model.asked();
    let (key, last) = asked.last().context("nothing was asked")?;
    assert_eq!(
        (key.as_deref(), last["model"].as_str()),
        (Some("Bearer secret"), Some("some/model"))
    );
    let messages = last["messages"].as_array().context("no messages")?;
    assert_eq!(messages[2]["reasoning"], "hm");
    let answer = |at: usize| messages[at]["content"].as_str().unwrap_or_default();
    assert!(
        answer(3).contains("1\tdef save(amount):") && answer(3).contains("function pay"),
        "{}",
        answer(3)
    );
    // It has no tool to change anything with.
    assert!(answer(6).contains("`write` is no tool of yours"), "{}", answer(6));
    assert_eq!(read_to_string(place.join("shop/b.py"))?, "def sell():\n    return 1\n");
    // Each part said it once: it is by who said it, whoever that claimed to be.
    let (_, notes) = run(&place, &["notes", "slop"])?;
    assert_eq!(notes, "bank/a.py:save\n  slop: does nothing\n".repeat(2));
    // Where nobody answers, what was found before is still there.
    let refused =
        Model::start(|_, _| json!({ "status": 401, "error": { "message": "no such key" } }))?;
    assert_eq!(work(&place, &refused, "slop", &[])?.0, Some(2));
    assert_eq!(run(&place, &["notes", "slop"])?.1, notes);
    // Nor is it gone where only one of the two parts was looked at again.
    let half = Model::start(|_, _| {
        static ASKED: AtomicUsize = AtomicUsize::new(0);
        match ASKED.fetch_add(1, Ordering::Relaxed) {
            0 => says("fine"),
            _ => json!({ "status": 401, "error": { "message": "no such key" } }),
        }
    })?;
    let (_, said) = work(&place, &half, "slop", &["--parallel", "1"])?;
    assert!(said.contains("2 pieces of work, 1 not done"), "{said}");
    assert_eq!(run(&place, &["notes", "slop"])?.1, notes);
    // Who looks again does not say it twice.
    work(&place, &model, "slop", &["--parallel", "1"])?;
    assert_eq!(run(&place, &["notes"])?.1.lines().count(), 0);
    Ok(())
}

/// Whether it is done, the linter says, and not who did it; and it may change what is its own.
#[test]
fn it_is_done_when_the_linter_says_so() -> Result<()> {
    let place = made("held")?;
    let model = Model::start(|_, times| match times {
        0 => says("all is well"),
        1 => {
            let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
            let root = root.canonicalize().unwrap_or_default();
            let root = root.display();
            let spec = format!(
                "language \"{root}/domain/parsing/languages/python.toml\"\nrule \"untracked\" \"{root}/target/wasm32-wasip2/release/untracked.wasm\"\nuntracked max=20\n"
            );
            calls(&[
                ("write", json!({ "path": "arch/arch.spec", "text": spec })),
                ("write", json!({ "path": "bank/a.py", "text": "" })),
                ("write", json!({ "path": "../elsewhere", "text": "" })),
                ("lock", json!({})),
            ])
        }
        _ => says("now it is"),
    })?;
    let (code, said) = work(&place, &model, "scope", &[])?;
    assert_eq!(code, Some(0), "{said}");
    assert!(said.contains("now it is"), "{said}");
    let asked = model.asked();
    let last = &asked.last().context("nothing was asked")?.1["messages"];
    let answer = |at: usize| last[at]["content"].as_str().unwrap_or_default().to_owned();
    assert!(answer(3).contains("there is no arch.spec"), "{}", answer(3));
    assert_eq!(answer(5), "arch/arch.spec is written");
    assert!(
        answer(6).contains("you may change .gitignore, arch/arch.spec, and not bank/a.py"),
        "{}",
        answer(6)
    );
    assert!(answer(7).contains("is not in"), "{}", answer(7));
    assert_eq!(answer(8), "locked");
    assert!(!read_to_string(place.join("bank/a.py"))?.is_empty());
    Ok(())
}

/// One that never ends is ended, and what does not answer is said.
#[test]
fn it_takes_no_more_than_it_may() -> Result<()> {
    let place = made("ended")?;
    let model = Model::start(|_, _| calls(&[("files", json!({}))]))?;
    let (code, said) = work(&place, &model, "names", &["--turns", "3"])?;
    assert_eq!(code, Some(2), "{said}");
    assert!(said.contains("not done: reached the max turns limit of 3"), "{said}");
    assert_eq!(model.asked().len(), 6);
    let (_, said) = work(&place, &model, "names", &["--tokens", "150"])?;
    assert!(said.contains("not done: it was not done with 150 tokens"), "{said}");
    let refused =
        Model::start(|_, _| json!({ "status": 401, "error": { "message": "no such key" } }))?;
    let (code, said) = work(&place, &refused, "names", &[])?;
    assert!(code == Some(2) && said.contains("no such key"), "{said}");
    // What is refused is not asked for again.
    assert_eq!(refused.asked().len(), 2);
    let (code, said) = run(&place, &["run", "names", "--model", "x", "--key", "NOT_THERE"])?;
    assert!(code == Some(1) && said.contains("NOT_THERE"), "{said}");
    Ok(())
}

/// All that is read is sent away: what Git does not know of is not, and neither is what a link leads to.
#[test]
fn nothing_is_sent_that_is_not_of_the_code() -> Result<()> {
    let place = made("sent")?;
    write(place.join(".gitignore"), ".env\n")?;
    write(place.join(".env"), "KEY=secret")?;
    symlink("/etc/hosts", place.join("bank/hosts"))?;
    let model = Model::start(|_, times| match times {
        0 => calls(&[
            ("read", json!({ "path": ".env" })),
            ("read", json!({ "path": "bank/hosts" })),
            ("read", json!({ "path": "bank/a.py", "from": 2, "to": 2 })),
        ]),
        _ => says("done"),
    })?;
    work(&place, &model, "weak", &[])?;
    let asked = model.asked();
    let last = &asked.last().context("nothing was asked")?.1["messages"];
    let answer = |at: usize| last[at]["content"].to_string();
    assert!(answer(3).contains("is no file that Git knows of"), "{}", answer(3));
    assert!(answer(4).contains("leads elsewhere"), "{}", answer(4));
    assert!(answer(5).contains("return amount"), "{}", answer(5));
    assert!(!last.to_string().contains("KEY=secret"));
    Ok(())
}

/// An endpoint that does not say what it takes cannot be held to a limit: that is said, and not taken for nothing.
#[test]
fn a_limit_that_cannot_be_held_is_said() -> Result<()> {
    let place = made("unsaid")?;
    let model = Model::start(|_, times| {
        let mut answer = if times == 0 { calls(&[("files", json!({}))]) } else { says("done") };
        answer["usage"] = Value::Null;
        answer
    })?;
    let (code, said) = work(&place, &model, "weak", &[])?;
    assert!(code == Some(2) && said.contains("does not say how many tokens it takes"), "{said}");
    let (code, said) = work(&place, &model, "weak", &["--tokens", "0"])?;
    assert_eq!(code, Some(0), "{said}");
    Ok(())
}

/// Those that change the spec come first, and what goes wrong with one keeps no other from being told of.
#[test]
fn who_changes_something_comes_first() -> Result<()> {
    let place = made("ordered")?;
    let model = Model::start(|_, _| says("looked at it"))?;
    let (_, said) =
        run(&place, &["run", "--model", "some/model", "--url", &model.url, "--key", "THE_KEY"])?;
    let at = |name: &str| said.find(&format!("\n## {name}")).unwrap_or(usize::MAX);
    assert!(
        at("scope") < at("duplicates of bank") && at("entities") < at("slop of bank"),
        "{said}"
    );
    assert!(at("weak of shop") < usize::MAX, "{said}");
    Ok(())
}

/// Each tool says what it takes, also where that is nothing: not every endpoint takes it as said.
#[test]
fn each_tool_says_what_it_takes() -> Result<()> {
    let place = made("tools")?;
    let model = Model::start(|_, _| says("done"))?;
    work(&place, &model, "scope", &[])?;
    let asked = model.asked();
    let tools = asked.first().context("nothing was asked")?.1["tools"].clone();
    let tools = tools.as_array().context("no tools")?.clone();
    assert!(!tools.is_empty());
    assert!(tools.iter().all(|tool| tool["function"]["parameters"]["properties"].is_object()));
    Ok(())
}
