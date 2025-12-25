# Network Monitor - Fixes Applied & Usage Guide

## Overview
This document details all fixes applied to make the network monitoring application fully functional, along with usage instructions and troubleshooting tips.

---

## ✅ Issues Fixed

### 1. **Tauri Configuration**
- **Fixed**: Bundle identifier warning (`com.networkmonitor.app` → `com.networkmonitor.desktop`)
- **File**: `src-tauri/tauri.conf.json`

### 2. **Missing Event Permissions**
- **Fixed**: Added required Tauri event permissions for real-time packet updates
- **File**: `src-tauri/capabilities/default.json`
- **Added Permissions**:
  - `core:event:allow-listen`
  - `core:event:allow-emit`

### 3. **macOS Process Monitoring (CRITICAL)**
- **Fixed**: Fully implemented macOS process monitoring using `lsof` and `ps` commands
- **File**: `src-tauri/src/process/macos.rs`
- **Features**:
  - Process identification by network connection (IP:port)
  - Multiple fallback strategies for connection matching
  - Process info extraction (PID, name, path)
  - Active process enumeration with deduplication

### 4. **Protocol Enum Case Mismatch**
- **Fixed**: Corrected Protocol enum variant names (`TCP/UDP` → `Tcp/Udp`)
- **File**: `src-tauri/src/process/macos.rs`

### 5. **Code Quality**
- **Fixed**: Removed unused imports and variables
- **Files**:
  - `src-tauri/src/main.rs`
  - `src-tauri/src/capture/parser.rs`
  - `src-tauri/src/capture/packet_capture.rs`

### 6. **Frontend API Access**
- **Fixed**: Improved Tauri API access with better error handling
- **File**: `src/js/api.js`
- **Changes**: Added proper error checking for `window.__TAURI__` availability

### 7. **Enhanced Logging**
- **Added**: Comprehensive console logging for debugging
- **Files**: `src/js/app.js`, `src/js/api.js`
- **Benefits**: Easier troubleshooting of button clicks and API calls

---

## 🚀 How to Run the Application

### Development Mode (with hot reload)
```bash
npm run dev
```

### Production Build
```bash
npm run build
```

The built application will be located at:
- **App Bundle**: `src-tauri/target/release/bundle/macos/Network Monitor.app`
- **DMG Installer**: `src-tauri/target/release/bundle/dmg/Network Monitor_0.1.0_aarch64.dmg`

---

## ⚠️ Important: Required Permissions

### macOS Permissions

The application requires elevated permissions to:
1. **Capture network packets** - Requires admin privileges
2. **Run `lsof` command** - To identify processes by network connection
3. **Access network interfaces** - Via pnet library

### Running with Required Permissions

**Option 1: Grant permissions via System Settings**
1. Open System Settings → Privacy & Security → Full Disk Access
2. Add the Network Monitor app to the allowed applications

**Option 2: Run with sudo (Development)**
```bash
sudo npm run dev
```

**Note**: For production use, the app should be properly code-signed and notarized with appropriate entitlements.

---

## 🐛 Troubleshooting

### Buttons Not Working

If buttons (Start, Stop, Clear, Export) don't respond:

1. **Open DevTools Console** (if running in dev mode)
   - Check for JavaScript errors
   - Look for Tauri API availability errors

2. **Check Console Logs**
   - You should see: `"Initializing event listeners..."`
   - When clicking buttons, you should see: `"[Button name] button clicked"`

3. **Verify Tauri API is available**
   - Open browser console and check: `window.__TAURI__`
   - Should return an object with `core` and `event` properties

4. **Common Causes**:
   - JavaScript module loading error
   - Tauri API not initialized
   - CSP (Content Security Policy) blocking scripts

### Headers Not Showing in Packet Details

Headers are protocol-specific:
- **TCP packets**: Show Sequence, Acknowledgement, Flags, Window
- **UDP packets**: Show Length
- **ICMP packets**: Show Type

If no headers appear:
1. Click on a TCP or UDP packet (not ICMP or Unknown)
2. Check browser console for errors in `showPacketDetails()`
3. Verify packet was captured with headers (check backend logs)

### No Packets Being Captured

1. **Check Permissions**: Ensure the app has network capture permissions
2. **Check Network Interface**: The app automatically selects the first non-loopback interface
3. **Check Process Monitoring**:
   - macOS: Verify `lsof` and `ps` commands work: `lsof -i`
   - If permission denied, run with `sudo`

4. **View Backend Logs**: Check terminal output for Rust errors

### Process Names Show as "Unknown"

This happens when:
- Process exited before lookup
- Insufficient permissions to query process info
- `lsof` can't find the owning process

**Solution**: Run the app with elevated permissions (sudo)

---

## 📊 Application Features

### Real-Time Monitoring
- Captures all TCP, UDP, and ICMP packets
- Associates packets with processes (PID, name, path)
- Updates UI in real-time via Tauri events

### Filtering
- **By Application**: Select specific processes from sidebar
- **By Protocol**: TCP, UDP, ICMP
- **By Direction**: Incoming, Outgoing

### Packet Details
- Click any packet row to view full details
- Shows headers, payload (hex + ASCII), connection info
- Process information including command line path

### Data Export
- Export all captured packets to JSON
- Includes full packet metadata and process info

### Statistics
- Total packets & bytes
- Active connections
- Unique processes
- Real-time updates

---

## 🔍 Console Logging

The application now includes comprehensive logging:

### Startup Logs
```
Initializing event listeners...
Event listeners initialized
Network Monitor initialized
```

### Button Click Logs
```
Start monitoring button clicked
Calling API.startMonitoring()...
Monitoring started successfully
```

### Error Logs
All errors are logged to console with context:
```
Failed to start monitoring: [error details]
```

---

## 🏗️ Architecture

### Frontend (Vanilla JavaScript)
- `src/index.html` - UI structure
- `src/css/style.css` - Dark-themed styling
- `src/js/app.js` - Main application logic & event handling
- `src/js/api.js` - Tauri IPC wrapper
- `src/js/utils.js` - Formatting utilities

### Backend (Rust/Tauri)
- `src-tauri/src/main.rs` - Tauri entry point
- `src-tauri/src/commands.rs` - IPC command handlers
- `src-tauri/src/core/manager.rs` - Network manager orchestration
- `src-tauri/src/capture/` - Packet capture (pnet library)
- `src-tauri/src/process/` - Platform-specific process monitoring
  - `macos.rs` - Uses `lsof` and `ps` commands
  - `linux.rs` - Uses `/proc` filesystem
  - `windows.rs` - Uses Windows IP Helper API

---

## 🔧 Development Tips

### Viewing Rust Logs
```bash
RUST_LOG=debug npm run dev
```

### Viewing JavaScript Errors
- In development, DevTools are available
- Press `Cmd+Option+I` (macOS) to open DevTools

### Testing Process Monitoring
```bash
# Test lsof command directly
lsof -i TCP:443 -n -P

# Test ps command
ps -p <PID> -o comm=,args=
```

### Rebuilding After Changes
```bash
# Clean build
npm run build

# Or just Rust backend
cd src-tauri && cargo build --release
```

---

## 📝 Known Limitations

1. **Requires elevated permissions** on macOS for full functionality
2. **Process matching** may fail for very short-lived connections
3. **Large packet payloads** (>4KB) are truncated to prevent memory issues
4. **Display limited to 100 most recent packets** for performance

---

## 🎯 Next Steps

If the application still isn't working:

1. **Run the app** and open the browser console (DevTools)
2. **Check for error messages** in both console and terminal
3. **Verify permissions** - try running with `sudo` in development
4. **Test individual components**:
   - Can you see the UI?
   - Do buttons show console logs when clicked?
   - Is `window.__TAURI__` defined?
   - Are there any CSP errors?

5. **Report specific errors** with:
   - Console error messages
   - Terminal output
   - Steps to reproduce

---

## ✨ Summary

All critical issues have been fixed:
- ✅ Tauri configuration corrected
- ✅ Event permissions added
- ✅ macOS process monitoring fully implemented
- ✅ Enum case mismatches fixed
- ✅ Code quality improved
- ✅ Frontend API access enhanced
- ✅ Comprehensive logging added

The application should now work as expected on macOS with appropriate permissions!
