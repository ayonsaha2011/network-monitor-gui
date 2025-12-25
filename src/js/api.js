/**
 * Tauri API wrapper for network monitor commands
 */

// Helper to ensure Tauri API is available
const getTauriInvoke = () => {
    if (!window.__TAURI__ || !window.__TAURI__.core) {
        throw new Error('Tauri API not available');
    }
    return window.__TAURI__.core.invoke;
};

const getTauriListen = () => {
    if (!window.__TAURI__ || !window.__TAURI__.event) {
        throw new Error('Tauri event API not available');
    }
    return window.__TAURI__.event.listen;
};

/**
 * Start monitoring network traffic
 */
export async function startMonitoring() {
    return await getTauriInvoke()('start_monitoring');
}

/**
 * Stop monitoring network traffic
 */
export async function stopMonitoring() {
    return await getTauriInvoke()('stop_monitoring');
}

/**
 * Get list of active processes with network activity
 */
export async function getActiveProcesses() {
    return await getTauriInvoke()('get_active_processes');
}

/**
 * Get full details for a specific packet
 */
export async function getPacketDetails(id) {
    return await getTauriInvoke()('get_packet_details', { id });
}

/**
 * Get monitoring statistics
 */
export async function getStatistics() {
    return await getTauriInvoke()('get_statistics');
}

/**
 * Export packets to file
 */
export async function exportPackets(format = 'json') {
    return await getTauriInvoke()('export_packets', { format });
}

/**
 * Clear all stored packets
 */
export async function clearPackets() {
    return await getTauriInvoke()('clear_packets');
}

/**
 * Check if monitoring is currently active
 */
export async function isMonitoring() {
    return await getTauriInvoke()('is_monitoring');
}

/**
 * Get all captured packets
 */
export async function getAllPackets() {
    return await getTauriInvoke()('get_all_packets');
}

/**
 * Listen for network packet events
 */
export function onNetworkPacket(callback) {
    return getTauriListen()('network_packet', (event) => callback(event.payload));
}

/**
 * Listen for monitoring status changes
 */
export function onMonitoringStatus(callback) {
    return getTauriListen()('monitoring_status', (event) => callback(event.payload));
}

/**
 * Listen for error events
 */
export function onError(callback) {
    return getTauriListen()('error', (event) => callback(event.payload));
}
