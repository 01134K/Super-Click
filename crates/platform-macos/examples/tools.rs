//! Runs the file tools on paths from the command line, without the ring.
//! cargo run -p super-click-macos --example tools -- pdf|zip|copy <files…>

use std::path::PathBuf;

use super_click_macos::files;

fn main() {
    let mut args = std::env::args().skip(1);
    let tool = args.next().unwrap_or_default();
    let paths: Vec<PathBuf> = args.map(PathBuf::from).collect();
    match tool.as_str() {
        "pdf" => println!("{:?}", files::images_to_pdf(&paths)),
        "zip" => println!("{:?}", files::compress(&paths)),
        "copy" => println!("{:?}", files::copy_paths(&paths)),
        _ => eprintln!("usage: tools pdf|zip|copy <files…>"),
    }
}
