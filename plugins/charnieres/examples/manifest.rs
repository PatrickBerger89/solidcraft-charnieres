//! Écrit le plugin.json du plugin : `cargo run --quiet -p charnieres --example charnieres-manifest`.

fn main() {
    print!("{}", charnieres::plugin_json());
}
