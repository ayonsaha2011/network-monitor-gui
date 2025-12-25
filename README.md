# Network Monitor

A cross-platform network monitoring application built with Rust and Tauri. Monitor all system network calls in real-time, filter by application, and view full details for any call.

## Features

- **Real-time Network Monitoring**: Capture all network packets in real-time
- **Application Filtering**: Filter network calls by application/process
- **Full Packet Details**: View complete packet information including headers and payloads
- **Cross-platform**: Works on Windows, macOS, and Linux
- **Modern UI**: Clean, dark-themed interface built with vanilla HTML/CSS/JavaScript
- **Statistics**: Track total packets, bytes, active connections, and unique processes
- **Export**: Export captured packets to JSON format

## Requirements

### Development
- Rust 1.70 or later
- Node.js 18 or later
- npm or yarn

### Runtime
- **Windows**: Windows 10 or later (requires administrator privileges)
- **macOS**: macOS 10.15 (Catalina) or later (requires root privileges)
- **Linux**: Any modern Linux distribution (requires CAP_NET_RAW or root)

## Installation

### From Source

1. Clone the repository:
```bash
git clone <repository-url>
cd network-monitor-gui
```

2. Install dependencies:
```bash
npm install
```

3. Build and run in development mode:
```bash
npm run dev
```

4. Build for production:
```bash
npm run build
```

The built application will be in the `src-tauri/target/release/bundle/` directory.

### Pre-built Binaries

Download the appropriate binary for your platform from the [Releases](../../releases) page.

## Usage

### Starting Monitoring

1. Launch the application
2. Click the "Start Monitoring" button
3. The application will begin capturing network packets
4. Packets will appear in the main list in real-time

### Filtering by Application

1. Look at the "Applications" sidebar on the left
2. Uncheck "All Applications"
3. Select the applications you want to monitor
4. The packet list will update to show only packets from selected applications

### Viewing Packet Details

1. Click on any packet in the list
2. A modal will appear with full details:
   - General information (timestamp, protocol, direction, size)
   - Connection information (source/destination IP and port)
   - Process information (PID, name, path)
   - Headers (protocol-specific headers)
   - Payload (hex and ASCII representation)

### Exporting Packets

1. Click the "Export" button
2. Packets will be downloaded as a JSON file

### Clearing Data

1. Click the "Clear" button
2. Confirm the action to clear all captured packets

## Project Structure

```
network-monitor-gui/
├── src/                      # Frontend source
│   ├── index.html            # Main HTML file
│   ├── css/
│   │   └── style.css        # Styles
│   └── js/
│       ├── app.js           # Main application logic
│       ├── api.js           # Tauri API wrapper
│       └── utils.js         # Utility functions
├── src-tauri/               # Rust backend
│   ├── src/
│   │   ├── main.rs         # Tauri entry point
│   │   ├── commands.rs     # Tauri command handlers
│   │   ├── core/           # Core modules
│   │   │   ├── manager.rs  # Network manager
│   │   │   ├── packet.rs   # Packet data structures
│   │   │   └── storage.rs  # In-memory storage
│   │   ├── capture/        # Packet capture
│   │   │   ├── packet_capture.rs
│   │   │   └── parser.rs
│   │   └── process/       # Process monitoring
│   │       ├── base.rs
│   │       ├── process_monitor.rs
│   │       ├── windows.rs
│   │       ├── macos.rs
│   │       └── linux.rs
│   ├── Cargo.toml
│   └── tauri.conf.json
├── package.json
└── README.md
```

## Architecture

The application uses a modular architecture with clear separation of concerns:

- **Frontend**: Vanilla HTML/CSS/JavaScript communicating with Tauri
- **Backend**: Rust with Tauri framework
- **Packet Capture**: Platform-specific implementations using libpcap
- **Process Monitoring**: Platform-specific APIs for process-to-socket mapping

For detailed architecture information, see [`plans/architecture.md`](plans/architecture.md).

## Platform-Specific Notes

### Windows
- Requires **administrator privileges** for packet capture
- Uses WinPcap/Npcap (install Npcap from https://npcap.com/)
- Uses Windows IP Helper API for process association

### macOS
- Requires **root privileges** (run with `sudo`)
- Uses libpcap for packet capture
- Uses proc_pidinfo for process association

### Linux
- Requires **CAP_NET_RAW** capability or root privileges
- Uses libpcap or AF_PACKET socket for packet capture
- Uses /proc filesystem for process association

## Security Considerations

- This application requires elevated privileges to capture network packets
- All data is stored locally; nothing is sent to external servers
- Encrypted traffic (HTTPS, TLS) will show only metadata, not actual content
- Use responsibly and in accordance with local laws and regulations

## Troubleshooting

### "Failed to start monitoring" error

- Ensure you're running with appropriate privileges:
  - Windows: Run as Administrator
  - macOS: Run with `sudo`
  - Linux: Run with `sudo` or set CAP_NET_RAW capability

### No packets appearing

- Check that you have an active network connection
- Verify that the network interface is selected correctly
- Some network interfaces may not be accessible (e.g., virtual adapters)

### Process information not showing

- Process association may not work on all platforms
- Some connections may not be associated with a process
- This is a known limitation of the underlying OS APIs

## Development

### Adding New Features

1. Add Tauri commands in [`src-tauri/src/commands.rs`](src-tauri/src/commands.rs)
2. Add API wrappers in [`src/js/api.js`](src/js/api.js)
3. Update UI in [`src/index.html`](src/index.html) and [`src/css/style.css`](src/css/style.css)
4. Add application logic in [`src/js/app.js`](src/js/app.js)

### Testing

Run tests with:
```bash
cd src-tauri
cargo test
```

## License

[Your License Here]

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

## Acknowledgments

- [Tauri](https://tauri.app/) - Cross-platform desktop framework
- [pnet](https://github.com/libpnet/libpnet) - Networking library for Rust
- [libpcap](https://www.tcpdump.org/) - Packet capture library
