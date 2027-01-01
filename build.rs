fn main() {
    #[cfg(windows)]
    {
        let mut res = winresource::WindowsResource::new();
        if std::path::Path::new("Assets/app_icon.ico").exists() {
            res.set_icon("Assets/app_icon.ico");
        }
        res.set("ProductName", "Key Trigger");
        res.set("FileDescription", "Key Trigger");
        res.set("CompanyName", "Key Trigger");
        let profile = std::env::var("PROFILE").unwrap_or_default();
        if profile == "release" {
            res.set_manifest(
                r#"<?xml version="1.0" encoding="utf-8"?>
<assembly manifestVersion="1.0" xmlns="urn:schemas-microsoft-com:asm.v1">
  <assemblyIdentity version="2.0.0.0" name="KeyTrigger.app"/>
  <trustInfo xmlns="urn:schemas-microsoft-com:asm.v2">
    <security>
      <requestedPrivileges xmlns="urn:schemas-microsoft-com:asm.v3">
        <requestedExecutionLevel level="requireAdministrator" uiAccess="false" />
      </requestedPrivileges>
    </security>
  </trustInfo>
  <compatibility xmlns="urn:schemas-microsoft-com:compatibility.v1">
    <application>
      <supportedOS Id="{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}" />
    </application>
  </compatibility>
</assembly>"#,
            );
        }
        let _ = res.compile();
    }
}
