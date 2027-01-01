// Rebuild when a migration is added or changed, so `sqlx::migrate!` embeds the current files.
fn main() {
    println!("cargo:rerun-if-changed=../../migrations");
}
