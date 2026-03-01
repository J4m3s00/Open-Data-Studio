use std::{fs, path::Path};

use anyhow::Context;
use backend::models::{auth, notes};
use schemars::Schema;

macro_rules! schemas {
    ( $( $ty:ty ),+ $(,)? ) => {
        &[
            $(
                schemars::schema_for!($ty),
            )+
        ]
    };
}

fn main() -> anyhow::Result<()> {
    let output_dir = Path::new("schemas");
    let types: &[(&str, &[Schema])] = &[
        (
            "Auth",
            schemas![
                auth::RegisterRequest,
                auth::LoginRequest,
                auth::TokenResponse
            ],
        ),
        (
            "Notes",
            schemas![
                notes::CreateNoteRequest,
                notes::UpdateNoteRequest,
                notes::NoteResponse
            ],
        ),
    ];

    // Clear the output dir
    if output_dir.exists() {
        fs::remove_dir_all(output_dir).context("Clearing output directory")?;
    }
    fs::create_dir_all(output_dir).context("Creating output directory")?;

    for (group, types) in types.into_iter() {
        let json = serde_json::to_string_pretty(types)?;

        fs::write(output_dir.join(format!("{group}.json")), json)
            .context(format!("Writing {group} json schema to disk"))?;
    }
    println!("✅ JSON schemas generated successfully.");
    Ok(())
}
