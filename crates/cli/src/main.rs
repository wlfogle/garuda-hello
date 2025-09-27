use garuda_hello_common::{VersionInfo, PROJECT_NAME};

fn main() {
    let info = VersionInfo::new();
    println!(
        "{} CLI v{}\n\nCommands (stub):\n  enroll          Enroll face or fingerprint\n  list            List enrolled templates\n  delete <id>     Delete an enrollment\n  verify          Trigger a verification (test)\n\nNote: Functionality not implemented yet.",
        PROJECT_NAME,
        info.version
    );
}
