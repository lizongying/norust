use std::{env, fs, path::Path};

const SYN_SERDE_VERSION: &str = "0.3.2";

fn main() {
    let mut args = env::args().skip(1);
    let input = args.next().expect("usage: rust2json <input.rs> <output.json>");
    let output = args.next().expect("usage: rust2json <input.rs> <output.json>");
    let src = fs::read_to_string(&input).expect("read input");
    let ast: syn::File = syn::parse_file(&src).expect("parse rust source");
    let json_str = syn_serde::json::to_string(&ast);

    // Inject deterministic provenance markers at the top. syn-serde itself
    // emits only {attrs,items}. _source stores only the file name (never an
    // absolute path) so fixtures are reproducible across machines.
    let mut value: serde_json::Value = serde_json::from_str(&json_str).expect("reparse json");
    let obj = value.as_object_mut().expect("root must be object");
    obj.insert("_syn-serde".to_string(), serde_json::json!(SYN_SERDE_VERSION));
    let base = Path::new(&input)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("input.rs");
    obj.insert("_source".to_string(), serde_json::json!(base));
    let final_json = serde_json::to_string(&value).expect("serialize final json");

    fs::write(&output, &final_json).expect("write output");
    eprintln!(
        "rust2json: {} -> {} ({} bytes)",
        input,
        output,
        final_json.len()
    );
}
