#![forbid(unsafe_code)]

use std::env;
use std::fs;
use std::path::Path;
use std::process;

use scp_handoff::{acquire, audit_json, generate_from_json, validate_dir, ACQUISITION_COMPLETE};

fn main() {
    let mut args = env::args().skip(1);
    let Some(command) = args.next() else {
        eprintln!("usage: scp-handoff <audit|generate|validate|acquire> ...");
        process::exit(2);
    };
    let code = match command.as_str() {
        "audit" => cmd_audit(args.next()),
        "generate" => cmd_generate(args.next(), args.next()),
        "validate" => cmd_validate(args.next()),
        "acquire" => cmd_acquire(args.next()),
        other => {
            eprintln!("unknown command: {other}");
            2
        }
    };
    process::exit(code);
}

fn cmd_audit(path: Option<String>) -> i32 {
    let Some(path) = path else {
        eprintln!("usage: scp-handoff audit <input.json>");
        return 2;
    };
    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(err) => {
            eprintln!("cannot read {path}: {err}");
            return 2;
        }
    };
    match audit_json(&text) {
        Ok(report) => {
            print!("{}", report.summary());
            if report.fired {
                1
            } else {
                0
            }
        }
        Err(refusals) => {
            print_refusals(&refusals);
            1
        }
    }
}

fn cmd_generate(input: Option<String>, out: Option<String>) -> i32 {
    let (Some(input), Some(out)) = (input, out) else {
        eprintln!("usage: scp-handoff generate <input.json> <outdir>");
        return 2;
    };
    let text = match fs::read_to_string(&input) {
        Ok(text) => text,
        Err(err) => {
            eprintln!("cannot read {input}: {err}");
            return 2;
        }
    };
    match generate_from_json(&text, Path::new(&out)) {
        Ok(done) => {
            println!("wrote {}", done.out_dir.display());
            println!("contract.json sha256: {}", done.contract_sha256);
            print!("{}", done.audit.summary());
            0
        }
        Err(refusals) => {
            print_refusals(&refusals);
            1
        }
    }
}

fn cmd_validate(dir: Option<String>) -> i32 {
    let Some(dir) = dir else {
        eprintln!("usage: scp-handoff validate <outdir>");
        return 2;
    };
    let report = validate_dir(Path::new(&dir));
    if report.accepted() {
        println!("ACCEPT");
        0
    } else {
        println!("REFUSE");
        for token in report.tokens() {
            println!("{token}");
        }
        1
    }
}

fn cmd_acquire(dir: Option<String>) -> i32 {
    let Some(dir) = dir else {
        eprintln!("usage: scp-handoff acquire <outdir>");
        return 2;
    };
    let acquisition = acquire(Path::new(&dir));
    if acquisition.complete() {
        println!("{ACQUISITION_COMPLETE}");
        0
    } else {
        println!("REFUSE");
        for token in acquisition.validation.tokens() {
            println!("{token}");
        }
        1
    }
}

fn print_refusals(refusals: &[scp_handoff::Refusal]) {
    println!("REFUSE");
    for refusal in refusals {
        println!("{}", refusal.token());
    }
}
