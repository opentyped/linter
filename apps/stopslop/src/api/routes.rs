mod annotations;
mod architecture;
mod catalog;
mod descriptions;
mod docs;
mod flows;
mod knowledge;
mod logs;
mod map;
mod openapi;
mod previews;
mod problems;
mod run;
mod selections;
mod targets;
mod templates;
mod tools;

use super::state::Resources;

pub(super) fn all() -> Resources {
    Resources::new()
        .merge(annotations::routes())
        .merge(architecture::routes())
        .merge(catalog::routes())
        .merge(descriptions::routes())
        .merge(docs::routes())
        .merge(templates::routes())
        .merge(run::routes())
        .merge(selections::routes())
        .merge(targets::routes())
        .merge(tools::routes())
        .merge(flows::routes())
        .merge(knowledge::routes())
        .merge(logs::routes())
        .merge(map::routes())
        .merge(previews::routes())
        .merge(problems::routes())
        .merge(openapi::routes())
}
