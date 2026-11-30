use std::env;
use std::net::{UdpSocket, IpAddr};
use std::process::Command;

fn main() {
    println!("=== SYSTEM ENVIRONMENT VARIABLES ===\n");
    
    // PATH
    print_env_var("PATH", "PATH");
    
    // HOME directory (Unix/Linux/macOS) or USERPROFILE (Windows)
    if cfg!(windows) {
        print_env_var("User Profile", "USERPROFILE");
    } else {
        print_env_var("HOME", "HOME");
    }
    
    // SHELL (Unix/Linux/macOS only)
    if !cfg!(windows) {
        print_env_var("SHELL", "SHELL");
    }
    
    // OS (Windows only)
    if cfg!(windows) {
        print_env_var("OS", "OS");
    }
    
    // USERNAME / USER
    if cfg!(windows) {
        print_env_var("USERNAME", "USERNAME");
    } else {
        print_env_var("USER", "USER");
    }
    
    // PWD (Unix/Linux/macOS)
    if !cfg!(windows) {
        print_env_var("PWD", "PWD");
    }
    
    // Current working directory (cross-platform)
    match env::current_dir() {
        Ok(path) => println!("Current Directory: {}", path.display()),
        Err(e) => println!("Current Directory: Error getting current directory: {}", e),
    }
    
    println!("\n=== NETWORK ENVIRONMENT VARIABLES ===\n");
    
    // HOSTNAME
    print_env_var("HOSTNAME", "HOSTNAME");
    
    // Alternative hostname methods
    get_hostname_alternative();
    
    // DOMAIN
    print_env_var("DOMAIN", "DOMAIN");
    print_env_var("USERDOMAIN", "USERDOMAIN"); // Windows domain
    print_env_var("COMPUTERNAME", "COMPUTERNAME"); // Windows computer name
    
    // IP Address
    get_local_ip();
    
    println!("\n=== ADDITIONAL SYSTEM INFO ===\n");
    
    // OS detection
    println!("Operating System: {}", get_os_info());
    
    // Architecture
    println!("Architecture: {}", env::consts::ARCH);
    
    // Additional useful environment variables
    print_env_var("LANG", "LANG");
    print_env_var("TERM", "TERM");
    
    if cfg!(windows) {
        print_env_var("PROCESSOR_ARCHITECTURE", "PROCESSOR_ARCHITECTURE");
        print_env_var("NUMBER_OF_PROCESSORS", "NUMBER_OF_PROCESSORS");
    }
}

fn print_env_var(label: &str, var_name: &str) {
    match env::var(var_name) {
        Ok(value) => println!("{}: {}", label, value),
        Err(_) => println!("{}: Not set or not available", label),
    }
}

fn get_hostname_alternative() {
    // Try to get hostname using system command as fallback
    let hostname = if cfg!(windows) {
        Command::new("hostname").output()
    } else {
        Command::new("hostname").output()
    };
    
    match hostname {
        Ok(output) => {
            if output.status.success() {
                let hostname_str = String::from_utf8_lossy(&output.stdout).trim().to_string();
                if !hostname_str.is_empty() {
                    println!("Hostname (via command): {}", hostname_str);
                }
            }
        }
        Err(_) => {
            // Try alternative environment variables
            if let Ok(computer_name) = env::var("COMPUTERNAME") {
                println!("Computer Name: {}", computer_name);
            }
        }
    }
}

fn get_local_ip() {
    match get_local_ip_address() {
        Some(ip) => println!("Local IP Address: {}", ip),
        None => println!("Local IP Address: Unable to determine"),
    }
}

fn get_local_ip_address() -> Option<IpAddr> {
    // Try to connect to a remote address to determine local IP
    // This doesn't actually send data, just determines routing
    let socket = UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect("8.8.8.8:80").ok()?;
    socket.local_addr().ok()?.ip().into()
}

fn get_os_info() -> String {
    if cfg!(target_os = "windows") {
        "Windows".to_string()
    } else if cfg!(target_os = "macos") {
        "macOS".to_string()
    } else if cfg!(target_os = "linux") {
        "Linux".to_string()
    } else if cfg!(target_os = "freebsd") {
        "FreeBSD".to_string()
    } else if cfg!(target_os = "openbsd") {
        "OpenBSD".to_string()
    } else if cfg!(target_os = "netbsd") {
        "NetBSD".to_string()
    } else {
        format!("Unknown ({})", env::consts::OS)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_env_var_exists() {
        // Test that PATH exists on all systems
        assert!(env::var("PATH").is_ok());
    }
    
    #[test]
    fn test_os_detection() {
        let os = get_os_info();
        assert!(!os.is_empty());
    }
}