use host::{Command, Own};

fn run(_: Own) {
    Command::new("ls");
    host::all::Command::new("ls");
    host::deep::Renamed::new("ls");
}
