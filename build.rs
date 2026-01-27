use std::env;
use std::fs;
use std::io::Write;
use std::path::Path;

fn main() {
    let out_dir = env::var("OUT_DIR").unwrap();
    let dest_path = Path::new(&out_dir).join("flags_data.rs");
    let flags_dir = Path::new("flags");

    let mut output = String::new();

    output.push_str("pub static FLAGS_DATA: &[(&str, &str)] = &[\n");

    if flags_dir.exists() {
        for entry in fs::read_dir(flags_dir).unwrap() {
            let entry = entry.unwrap();
            let path = entry.path();
            if path.is_file() {
                if let Some(file_name) = path.file_name().and_then(|n| n.to_str()) {
                    let content = fs::read_to_string(&path).unwrap_or_default();
                    let escaped = content.replace("\\", "\\\\").replace("\"", "\\\"");
                    output.push_str(&format!("    (\"{}\", r#\"{}\"#),\n", file_name, escaped));
                }
            }
        }
    }

    output.push_str("];\n");

    let mut f = fs::File::create(&dest_path).unwrap();
    f.write_all(output.as_bytes()).unwrap();

    println!("cargo:rerun-if-changed=flags/");
}
