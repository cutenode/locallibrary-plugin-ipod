//! The plugin's program: locallibrary runs it and talks the plugin protocol over its stdin and
//! stdout until it closes stdin.

fn main() {
    locallibrary_plugin_ipod::serve(std::io::stdin(), std::io::stdout());
}
