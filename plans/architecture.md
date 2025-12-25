# Network Monitor Application - Architecture Plan

## Overview
A cross-platform Tauri application that monitors all system network calls in real-time, with the ability to filter by application and view full details for any call.

## Technology Stack

### Backend (Rust)
- **Tauri 2.x** - Desktop application framework
- **tokio** - Async runtime
- **serde** - Serialization/deserialization
- **libpcap/pnet** - Packet capture (cross-platform)
- **platform-specific APIs** - Process/network association

### Frontend
- **Vanilla HTML/CSS/JavaScript**
- **Tauri API** - IPC communication

## System Architecture

```mermaid
graph TB
    subgraph "Frontend Layer"
        UI[Main UI]
        List[Network Call List]
        Filter[Application Filter]
        Details[Details Modal]
    end

    subgraph "Tauri IPC Layer"
        Commands[Tauri Commands]
        Events[Event Streaming]
    end

    subgraph "Backend Layer"
        Core[Core Manager]
        Capture[Packet Capture]
        Process[Process Monitor]
        Storage[Data Storage]
    end

    subgraph "Platform Layer"
        Win[Windows APIs]
        Mac[macOS APIs]
        Linux[Linux APIs]
    end

    subgraph "System"
        Network[Network Stack]
        Processes[Running Processes]
    end

    UI --> Commands
    List --> Commands
    Filter --> Commands
    Details --> Commands
    Commands --> Core
    Events --> UI
    Core --> Capture
    Core --> Process
    Core --> Storage
    Capture --> Win
    Capture --> Mac
    Capture --> Linux
    Process --> Win
    Process --> Mac
    Process --> Linux
    Win --> Network
    Win --> Processes
    Mac --> Network
    Mac --> Processes
    Linux --> Network
    Linux --> Processes
```

## Data Flow

```mermaid
sequenceDiagram
    participant UI as Frontend UI
    participant Tauri as Tauri IPC
    participant Core as Core Manager
    participant Capture as Packet Capture
    participant Process as Process Monitor
    participant System as OS Network Stack

    UI->>Tauri: Start Monitoring
    Tauri->>Core: start_monitoring()
    Core->>Capture: start_capture()
    Core->>Process: start_monitor()
    
    loop Real-time Capture
        System->>Capture: Network Packet
        Capture->>Core: Raw Packet
        Core->>Process: get_process_info(pid)
        Process-->>Core: Process Details
        Core->>Core: Enrich Packet Data
        Core->>Tauri: emit_event(packet)
        Tauri->>UI: network_packet event
        UI->>UI: Update Display
    end

    UI->>Tauri: Get Details (packet_id)
    Tauri->>Core: get_packet_details(packet_id)
    Core-->>Tauri: Full Packet Data
    Tauri-->>UI: Response
    UI->>UI: Show Details Modal
```

## Project Structure

```
network-monitor-gui/
├── src-tauri/
│   ├── Cargo.toml
│   ├── tauri.conf.json
│   ├── src/
│   │   ├── main.rs              # Tauri entry point
│   │   ├── lib.rs               # Library exports
│   │   ├── commands.rs          # Tauri command handlers
│   │   ├── core/
│   │   │   ├── mod.rs
│   │   │   ├── manager.rs       # Core manager
│   │   │   ├── packet.rs        # Packet data structures
│   │   │   └── storage.rs       # In-memory storage
│   │   ├── capture/
│   │   │   ├── mod.rs
│   │   │   ├── base.rs          # Capture trait
│   │   │   ├── pcap.rs          # libpcap implementation
│   │   │   └── parser.rs        # Packet parser
│   │   ├── process/
│   │   │   ├── mod.rs
│   │   │   ├── base.rs          # Process monitor trait
│   │   │   ├── windows.rs       # Windows implementation
│   │   │   ├── macos.rs         # macOS implementation
│   │   │   └── linux.rs         # Linux implementation
│   │   └── utils/
│   │       ├── mod.rs
│   │       └── helpers.rs
├── src/
│   ├── index.html               # Main HTML
│   ├── css/
│   │   └── style.css           # Styles
│   └── js/
│       ├── app.js              # Main app logic
│       ├── api.js              # Tauri API wrapper
│       ├── ui.js               # UI rendering
│       └── utils.js            # Utility functions
├── package.json
├── plans/
│   └── architecture.md         # This file
└── README.md
```

## Core Data Structures

### Network Packet
```rust
pub struct NetworkPacket {
    pub id: String,
    pub timestamp: i64,
    pub source_ip: String,
    pub source_port: u16,
    pub dest_ip: String,
    pub dest_port: u16,
    pub protocol: Protocol,
    pub process: Option<ProcessInfo>,
    pub size: usize,
    pub direction: PacketDirection,
    pub headers: Vec<Header>,
    pub payload: Option<Vec<u8>>,
}
```

### Process Info
```rust
pub struct ProcessInfo {
    pub pid: u32,
    pub name: String,
    pub path: String,
    pub command_line: Option<String>,
}
```

### Protocol
```rust
pub enum Protocol {
    TCP,
    UDP,
    ICMP,
    Unknown,
}
```

## Platform-Specific Implementation Details

### Windows
- **Packet Capture**: WinPcap/Npcap via libpcap bindings
- **Process Association**: GetExtendedTcpTable/GetExtendedUdpTable or ETW
- **Privileges**: Requires administrator privileges

### macOS
- **Packet Capture**: libpcap
- **Process Association**: proc_pidinfo with PROC_PIDLISTFDS
- **Privileges**: Requires root privileges (sudo)

### Linux
- **Packet Capture**: libpcap or AF_PACKET socket
- **Process Association**: /proc/net/{tcp,udp} + /proc/<pid>/fd
- **Privileges**: Requires CAP_NET_RAW or root

## Tauri Commands

| Command | Description |
|---------|-------------|
| `start_monitoring` | Start network monitoring |
| `stop_monitoring` | Stop network monitoring |
| `get_active_processes` | Get list of processes with network activity |
| `get_packet_details` | Get full details for a specific packet |
| `get_statistics` | Get monitoring statistics |
| `export_packets` | Export captured packets to file |

## Tauri Events

| Event | Description |
|-------|-------------|
| `network_packet` | New network packet captured |
| `monitoring_status` | Status update (started/stopped) |
| `error` | Error notification |

## Frontend UI Components

### Main Layout
- Header with app title and controls (Start/Stop)
- Sidebar with application filter
- Main area with network call list
- Status bar with statistics

### Network Call List
- Table view with columns:
  - Timestamp
  - Application
  - Protocol
  - Source (IP:Port)
  - Destination (IP:Port)
  - Size
  - Direction
- Real-time updates
- Click to view details

### Application Filter
- List of applications with network activity
- Checkbox to enable/disable filter
- Search functionality

### Details Modal
- Full packet information
- Headers display
- Payload display (hex + ASCII)
- Associated process details

## Security Considerations

1. **Privilege Requirements**
   - Application must run with elevated privileges
   - Add capability manifests for each platform
   - User notification about privilege requirements

2. **Data Privacy**
   - No automatic cloud upload
   - Local storage only
   - Clear data option

3. **Payload Handling**
   - Option to hide/show payloads
   - Truncate large payloads for display
   - Export option for full data

## Performance Considerations

1. **Rate Limiting**
   - Limit UI updates to avoid freezing
   - Batch packet events

2. **Memory Management**
   - Circular buffer for packet storage
   - Configurable retention period

3. **CPU Usage**
   - Packet parsing in background thread
   - Efficient data structures

## Development Phases

### Phase 1: Foundation
- Initialize Tauri project
- Set up basic UI structure
- Implement core data structures

### Phase 2: Packet Capture
- Implement libpcap integration
- Packet parsing
- Basic event streaming

### Phase 3: Process Association
- Implement platform-specific process monitoring
- Link packets to processes
- Application filtering

### Phase 4: UI Enhancement
- Details modal
- Filtering UI
- Statistics display

### Phase 5: Polish
- Error handling
- Performance optimization
- Cross-platform testing
- Documentation

## Dependencies

### Rust (Cargo.toml)
```toml
[dependencies]
tauri = { version = "2", features = ["shell-open"] }
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
tokio = { version = "1", features = ["full"] }
chrono = "0.4"
# Platform-specific
[target.'cfg(windows)'.dependencies]
windows = { version = "0.58", features = ["Win32_NetworkManagement_IpHelper"] }
[target.'cfg(target_os = "macos")'.dependencies]
libc = "0.2"
[target.'cfg(target_os = "linux")'.dependencies]
nix = "0.29"
```

## Known Limitations

1. **Process Association Accuracy**
   - Not all platforms provide perfect process-to-socket mapping
   - Some connections may not be associated with a process

2. **Encrypted Traffic**
   - TLS/HTTPS payloads will be encrypted
   - Only metadata visible for encrypted connections

3. **Performance on High Traffic**
   - May drop packets under very high network load
   - Consider filtering options for production use

## Future Enhancements

1. Traffic analysis and statistics
2. GeoIP lookup for remote addresses
3. Threat detection (malicious patterns)
4. Bandwidth usage graphs
5. Custom filters and rules
6. Packet injection (for testing)
