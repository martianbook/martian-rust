use martianbook::capture::capture;
use martianbook::write_report;

fn main() {
    capture(
        "load_data",
        || {
            println!("loading data");
        },
    );

    write_report();
}