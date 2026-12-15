mod lease;

use lease::{Error, Lease, Plan};

fn open(path: &str) -> Lease {
    Lease
}

fn find(path: &str) -> Option<Lease> {
    None
}

fn read(path: &str) -> std::result::Result<lease::Lease, Error> {
    Ok(Lease)
}

fn turn(plan: &Plan) -> Lease {
    Lease
}

fn all() -> Vec<Lease> {
    Vec::new()
}

fn count() -> usize {
    0
}

fn any() -> impl Send {
    Lease
}

impl Lease {
    fn new() -> Lease {
        Lease
    }
}

fn merge(leases: &[Lease]) -> Plan {
    Plan
}

fn pick(lease: Option<Lease>) -> Plan {
    Plan
}

fn from(path: &std::path::Path, name: String) -> Plan {
    Plan
}
