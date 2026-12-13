fn main() {
    let auth_api = "https://api.example.com/auth";
    let port_no = 8080;
    let can_access = true;
    let mut cpu_usage = 24.5;

    print_server_status(auth_api, port_no, cpu_usage, can_access);
    println!("Traffic spike detected...");

    cpu_usage += 59.5;
    print_server_status(auth_api, port_no, cpu_usage, can_access);
}

fn print_server_status(server_name: &str, port: i32, cpu_usage: f64, is_online: bool) {
    println!(
        "{} (port {}) | online: {} | CPU: {:.1}%",
        server_name, port, is_online, cpu_usage
    );
}
