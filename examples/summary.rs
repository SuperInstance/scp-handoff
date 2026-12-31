use std::path::PathBuf;

use scp_handoff::{acquire, generate_from_json, validate_dir};

fn main() {
    let root = std::env::var_os("TMPDIR")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    let dir = root.join("scp-handoff-example");
    let generated = generate_from_json(scp_handoff::conforming_fixture_json(), &dir)
        .expect("the conforming fixture generates");
    let report = validate_dir(&dir);
    println!("contract.json sha256: {}", generated.contract_sha256);
    if report.accepted() {
        println!("ACCEPT");
    } else {
        println!("REFUSE");
        for token in report.tokens() {
            println!("{token}");
        }
    }
    let acquisition = acquire(&dir);
    match acquisition.phrase() {
        Some(phrase) => println!("{phrase}"),
        None => println!("acquisition incomplete"),
    }
}
