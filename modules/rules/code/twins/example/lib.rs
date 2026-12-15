struct One {
    id: u32,
    name: String,
}

struct Other {
    id: u32,
    name: String,
    size: u8,
}

struct Third {
    id: u32,
    name: u8,
}

enum Job {
    Queued,
    Done,
    Failed,
}

enum Task {
    Queued,
    Done,
}
