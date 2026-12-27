fn main() {
    let version = include_str!("../../VERSION").trim();
    assert!(
        version.split('.').count() == 4
            && version.split('.').all(|part| {
                part.parse::<u32>()
                    .is_ok_and(|value| value.to_string() == part)
            }),
        "VERSION must contain four canonical decimal components"
    );
    println!("cargo:rerun-if-changed=../../VERSION");
    println!("cargo:rustc-env=APP_VERSION={version}");
    println!("cargo:rerun-if-changed=src");
    println!("cargo:rerun-if-changed=assets/AppIcon.svg");
    println!("cargo:rerun-if-changed=Cargo.toml");
    println!("cargo:rerun-if-changed=../../Cargo.lock");
    println!(
        "cargo:rustc-env=APP_BUILD_DATE={}",
        time::OffsetDateTime::now_utc().date()
    );
}
