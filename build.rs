fn main() {
    #[cfg(target_os = "windows")]
    {
        let mut resource = winres::WindowsResource::new();
        resource.set_icon("assets/icon.ico");
        resource.set("ProductName", "TARGET");
        resource.set("FileDescription", "TARGET - local LLM agent harness");
        resource.set("LegalCopyright", "MIT License");
        resource.set("OriginalFilename", "target.exe");
        if let Err(error) = resource.compile() {
            println!("cargo:warning=unable to embed the Windows icon: {error}");
        }
    }
    println!("cargo:rerun-if-changed=assets/icon.ico");
}
