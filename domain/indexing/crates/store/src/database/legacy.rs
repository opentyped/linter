//! Identify tables written by previous index versions without shipping their SQL.

use super::ownership::DECLARATION;
use hash::Sha256;

/// SHA-256 of the exact `SQLite` catalog SQL, including whitespace, without a semicolon.
/// Each revision identifies the schema that produced it. The earliest variants were
/// recorded together in 595b3c36. Never match an old table by its name alone.
const DEFINITIONS: &[(&str, &str)] = &[
    ("called", "1fbce074cf92eaaaf9e1c6f1c4ef8a7215357a22e7158c84caa1ab169f61531c"), // 595b3c36
    (DECLARATION, "b3d9d2122cc1aea057e0d8de31ac2939f449cdb5f47c8fc1df498d864b79bfb2"), // 595b3c36
    (DECLARATION, "426ff8ff64a3eaac8ae20d2e1b3c024f6f16885f078e5c963ded311347949a10"), // d486e7f9
    (DECLARATION, "4ead597f2a44f70345d9574b256b6cd6a731cfe6a38915942bcda8d1de6bca2f"), // 86c8f64f
    (DECLARATION, "a4b20a0cfcb8bf53521c16657ab8050b32248a9ed936fae63cd4906214cf0649"), // eb83278b
    (DECLARATION, "f2e2e73561d723cdeea5e9cdb0cfe61821267d1f4e5267dbbf445297dd890f8d"), // 2a905487
    ("embedding", "e357925e25119be36f4eb9d8cd181b2eff31b052394241b2c0131cc59926388c"), // d486e7f9
    ("file", "e1c5cf0216b4f5547bc61129beeca0b682fb85effa74d3d087afb2cb516bc0bf"),   // d486e7f9
    ("fingerprint", "44b1b988d8a6662059f3774fcaee01d580008b492b6a2d8c9ec1d3089f60678c"), // d486e7f9
    ("meaning", "a5023b569fd85352adcc5cbe41d1e8e5bde9e70ba77742267441bcd8ea92fc38"), // a27ff44a
    ("mention", "207e7b9bac18e379b3c1929335ff369074f9bba99cfb9450237430305dec849e"), // d486e7f9
    ("mention", "284b9d0198f3acef7a7a2f532653cbd27d6a9b6bfb218c0da719a478e67a3eab"), // c75dae05
    ("note", "9b8c098f0a7144fcc3e9ae20c0fc77d32feb7fa084f74bbd03218e81de8b3e59"),   // d486e7f9
    ("note", "705be9e935e39ff950a0933771c21d4a7129e71232abe68187f5c692f80e6a1f"),   // c75dae05
    ("origin", "b1d81bcc931bca679ef3e9a90bff5af3478496ea7288e5b84d64f53a55aa7b14"), // d29844f0
    ("posting", "ca4db2e1c8d3189829431be4bc95177ac9d59090f3bce77131bd79bd978920af"), // d486e7f9
    ("reference", "9ecc2c73a99c9a5ad7b98c905875e487b4032272e83997ea5bd7db3bf1e99a0c"), // d486e7f9
    ("reference", "54bcc70d5596bf383699040d19a58564185d8e5c00c0319fe681bb5e20ae8ed1"), // 86c8f64f
    ("reference", "7d93b8153cc38dbddcc437979144dcd1665f4a5a8a5d043f031f0b6d20c9a265"), // 0f363a6f
    ("stamp", "eae766fd3c24092e56baf941ffa80957b31c141db408da117d100f6d7d7b3231"),  // 03e3f242
    ("symbol", "caa566d5044a398eb055c5dedbf69e3ff79e77bc21fa9c01065abb4944b3bef8"), // c75dae05
    ("symbol", "bf92314c0a7a86d8db757c22626a37e18feec09ccb3da318558b796d4b3bf31f"), // 595b3c36
    ("symbol", "523a3e5275b0ea13ba3837185d10b8a3d08fdc639dc032b4edda5000bc157ed6"), // 595b3c36
    ("usage", "6db3bf5e98618e4975effe0bdcebee3ba87c785bb92308c89d9662bc707d8d1f"),  // 007148e6
    ("used", "31a1bd9f09c751522cd72dc891dba7f40bfaf5aed74547eb0b28f6458395caee"),   // c75dae05
    ("used", "5779bc2265e06c89771510b509aaeedb95245f88235533c440d85ed34871dc85"),   // 595b3c36
    ("word", "5ca30a2ce7df2e3160fe2df799eec057bb5b6ab461c35457c937f29515197c41"),   // a27ff44a
    ("word", "c6c3e800ce15d38fbdbd487e35bd9e5836c9c3908a8806639ed364a547b02ab5"),   // 595b3c36
];

pub(super) fn owns(name: &str, sql: &str) -> bool {
    let digest = Sha256::of(sql.as_bytes()).to_string();
    DEFINITIONS.contains(&(name, digest.as_str()))
}
