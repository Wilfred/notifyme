use notify_rust::Notification;

fn main() {
    Notification::new()
        .summary("Hello from Rust!")
        .body("This is a desktop notification triggered by notifyme.")
        .icon("dialog-information")
        .show()
        .expect("Failed to show notification");

    println!("Notification sent!");
}
