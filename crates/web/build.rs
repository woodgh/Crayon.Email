use std::{fs, path::Path};

fn main() {
    let dist = Path::new("../../frontend/dist");
    println!("cargo:rerun-if-changed={}", dist.display());
    let html = fs::read_to_string(dist.join("index.html"))
        .expect("Build the frontend before embedding the dashboard");
    for attribute in ["src=\"", "href=\""] {
        for part in html.split(attribute).skip(1) {
            let url = part.split('"').next().unwrap_or_default();
            if let Some(asset) = url.strip_prefix("/assets/") {
                assert!(
                    dist.join("assets").join(asset).is_file(),
                    "Missing dashboard asset {url}. Rebuild the frontend."
                );
            }
        }
    }
}
