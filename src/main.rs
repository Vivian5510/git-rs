use git_rs::app;

fn main() {
    let code: i32 = match app::run(std::env::args()) {
        Ok(_) => 0,
        Err(e) => {
            eprintln!("error: {e:#}");
            1
        }
    };

    std::process::exit(code);
}
