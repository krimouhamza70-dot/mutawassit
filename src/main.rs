mod app;
mod content;
mod figures;
mod gen;
mod markup;
mod progress;

fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(app::App);
}
