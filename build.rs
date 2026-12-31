fn main() {
    println!("cargo:rerun-if-changed=assets/Silicon.ico");
    println!("cargo:rerun-if-changed=assets/app.rc");
    embed_resource::compile("assets/app.rc", embed_resource::NONE)
        .manifest_required()
        .expect("Windows resource compiler");
}
