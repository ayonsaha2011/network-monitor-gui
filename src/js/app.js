/**
 * Network Monitor Application
 */

import * as API from './api.js';
import * as Utils from './utils.js';

// Application state
const state = {
    isMonitoring: false,
    packets: [],
    processes: new Set(),
    selectedProcesses: new Set(),
    protocolFilter: 'all',
    directionFilter: 'all',
    searchQuery: '',
    showAllApps: true
};

// DOM Elements
const elements = {
    startBtn: document.getElementById('startBtn'),
    stopBtn: document.getElementById('stopBtn'),
    clearBtn: document.getElementById('clearBtn'),
    exportBtn: document.getElementById('exportBtn'),
    statusDot: document.getElementById('statusDot'),
    statusText: document.getElementById('statusText'),
    searchApps: document.getElementById('searchApps'),
    showAllApps: document.getElementById('showAllApps'),
    appsList: document.getElementById('appsList'),
    protocolFilter: document.getElementById('protocolFilter'),
    directionFilter: document.getElementById('directionFilter'),
    packetsTableBody: document.getElementById('packetsTableBody'),
    totalPackets: document.getElementById('totalPackets'),
    totalBytes: document.getElementById('totalBytes'),
    activeConnections: document.getElementById('activeConnections'),
    uniqueProcesses: document.getElementById('uniqueProcesses'),
    detailsModal: document.getElementById('detailsModal'),
    closeModal: document.getElementById('closeModal'),
    showPayload: document.getElementById('showPayload'),
    // Detail elements
    detailId: document.getElementById('detailId'),
    detailTimestamp: document.getElementById('detailTimestamp'),
    detailProtocol: document.getElementById('detailProtocol'),
    detailDirection: document.getElementById('detailDirection'),
    detailSize: document.getElementById('detailSize'),
    detailSourceIp: document.getElementById('detailSourceIp'),
    detailSourcePort: document.getElementById('detailSourcePort'),
    detailDestIp: document.getElementById('detailDestIp'),
    detailDestPort: document.getElementById('detailDestPort'),
    detailPid: document.getElementById('detailPid'),
    detailProcessName: document.getElementById('detailProcessName'),
    detailProcessPath: document.getElementById('detailProcessPath'),
    detailHeaders: document.getElementById('detailHeaders'),
    detailPayload: document.getElementById('detailPayload'),
    headersSection: document.getElementById('headersSection'),
    payloadSection: document.getElementById('payloadSection')
};

// Event Listeners
function initEventListeners() {
    console.log('Initializing event listeners...');
    console.log('Start button element:', elements.startBtn);
    elements.startBtn.addEventListener('click', startMonitoring);
    elements.stopBtn.addEventListener('click', stopMonitoring);
    elements.clearBtn.addEventListener('click', clearPackets);
    elements.exportBtn.addEventListener('click', exportPackets);
    console.log('Event listeners initialized');
    const handleSearch = Utils.debounce((event) => {
        const value = event.target.value;
        state.searchQuery = value;
        updateAppsList();
    }, 300);
    elements.searchApps.addEventListener('input', handleSearch);
    elements.showAllApps.addEventListener('change', toggleShowAllApps);
    elements.protocolFilter.addEventListener('change', (e) => {
        state.protocolFilter = e.target.value;
        renderPackets();
    });
    elements.directionFilter.addEventListener('change', (e) => {
        state.directionFilter = e.target.value;
        renderPackets();
    });
    elements.closeModal.addEventListener('click', closeModal);
    elements.showPayload.addEventListener('change', togglePayloadDisplay);
    
    // Close modal when clicking outside
    elements.detailsModal.addEventListener('click', (e) => {
        if (e.target === elements.detailsModal) {
            closeModal();
        }
    });

    // Keyboard shortcuts
    document.addEventListener('keydown', (e) => {
        if (e.key === 'Escape') {
            closeModal();
        }
    });
}

// Monitoring Control
async function startMonitoring() {
    console.log('Start monitoring button clicked');
    try {
        console.log('Calling API.startMonitoring()...');
        await API.startMonitoring();
        console.log('Monitoring started successfully');
        state.isMonitoring = true;
        updateMonitoringStatus();
        elements.startBtn.disabled = true;
        elements.stopBtn.disabled = false;
    } catch (error) {
        console.error('Failed to start monitoring:', error);
        alert('Failed to start monitoring: ' + error);
    }
}

async function stopMonitoring() {
    try {
        await API.stopMonitoring();
        state.isMonitoring = false;
        updateMonitoringStatus();
        elements.startBtn.disabled = false;
        elements.stopBtn.disabled = true;
    } catch (error) {
        console.error('Failed to stop monitoring:', error);
        alert('Failed to stop monitoring: ' + error);
    }
}

function updateMonitoringStatus() {
    if (state.isMonitoring) {
        elements.statusDot.classList.add('running');
        elements.statusText.textContent = 'Running';
    } else {
        elements.statusDot.classList.remove('running');
        elements.statusText.textContent = 'Stopped';
    }
}

// Packet Handling
function handleNewPacket(packet) {
    // Add to state
    state.packets.unshift(packet);
    
    // Track process
    if (packet.process) {
        state.processes.add(packet.process.pid);
        updateAppsList();
    }
    
    // Update statistics
    updateStatistics();
    
    // Render
    renderPackets();
}

function renderPackets() {
    const filteredPackets = filterPackets();
    
    // Limit display to last 100 packets for performance
    const displayPackets = filteredPackets.slice(0, 100);
    
    elements.packetsTableBody.innerHTML = displayPackets.map(packet => `
        <tr data-packet-id="${packet.id}">
            <td>${Utils.formatTimestamp(packet.timestamp)}</td>
            <td>${packet.process ? Utils.escapeHtml(packet.process.name) : 'Unknown'}</td>
            <td><span class="protocol-badge ${Utils.getProtocolClass(packet.protocol)}">${Utils.formatProtocol(packet.protocol)}</span></td>
            <td>${packet.source_ip}:${packet.source_port}</td>
            <td>${packet.dest_ip}:${packet.dest_port}</td>
            <td>${Utils.formatBytes(packet.size)}</td>
            <td><span class="direction-badge ${Utils.getDirectionClass(packet.direction)}">${Utils.formatDirection(packet.direction)}</span></td>
        </tr>
    `).join('');

    // Add click handlers
    elements.packetsTableBody.querySelectorAll('tr').forEach(row => {
        row.addEventListener('click', () => {
            const packetId = row.dataset.packetId;
            showPacketDetails(packetId);
        });
    });

    // Show empty state if no packets
    if (displayPackets.length === 0) {
        elements.packetsTableBody.innerHTML = `
            <tr>
                <td colspan="7" class="empty-state">
                    <div class="empty-state-icon">📡</div>
                    <div class="empty-state-text">No network packets captured yet</div>
                </td>
            </tr>
        `;
    }
}

function filterPackets() {
    return state.packets.filter(packet => {
        // Protocol filter
        if (state.protocolFilter !== 'all' && packet.protocol.toLowerCase() !== state.protocolFilter) {
            return false;
        }
        
        // Direction filter
        if (state.directionFilter !== 'all' && packet.direction.toLowerCase() !== state.directionFilter) {
            return false;
        }
        
        // Process filter
        if (!state.showAllApps && packet.process) {
            if (!state.selectedProcesses.has(packet.process.pid)) {
                return false;
            }
        }
        
        return true;
    });
}

// Application Filter
function updateAppsList() {
    const searchTerm = state.searchQuery.toLowerCase();
    
    const filteredProcesses = Array.from(state.processes).filter(pid => {
        // Find process info from packets
        const packet = state.packets.find(p => p.process && p.process.pid === pid);
        if (!packet) return false;
        
        return packet.process.name.toLowerCase().includes(searchTerm) ||
               packet.process.path.toLowerCase().includes(searchTerm);
    });

    elements.appsList.innerHTML = filteredProcesses.map(pid => {
        const packet = state.packets.find(p => p.process && p.process.pid === pid);
        if (!packet) return '';
        
        const process = packet.process;
        const isSelected = state.selectedProcesses.has(pid);
        
        return `
            <label class="checkbox-item">
                <input type="checkbox" data-pid="${pid}" ${isSelected ? 'checked' : ''}>
                <span>${Utils.escapeHtml(process.name)}</span>
            </label>
        `;
    }).join('');

    // Add click handlers
    elements.appsList.querySelectorAll('input[type="checkbox"]').forEach(checkbox => {
        checkbox.addEventListener('change', (e) => {
            const pid = parseInt(e.target.dataset.pid);
            if (e.target.checked) {
                state.selectedProcesses.add(pid);
            } else {
                state.selectedProcesses.delete(pid);
            }
            renderPackets();
        });
    });
}

function toggleShowAllApps(e) {
    state.showAllApps = e.target.checked;
    renderPackets();
}

// Statistics
async function updateStatistics() {
    try {
        const stats = await API.getStatistics();
        elements.totalPackets.textContent = stats.total_packets.toLocaleString();
        elements.totalBytes.textContent = Utils.formatBytes(stats.total_bytes);
        elements.activeConnections.textContent = stats.active_connections.toLocaleString();
        elements.uniqueProcesses.textContent = stats.unique_processes.toLocaleString();
    } catch (error) {
        console.error('Failed to get statistics:', error);
    }
}

// Packet Details
async function showPacketDetails(packetId) {
    try {
        const packet = await API.getPacketDetails(packetId);
        if (!packet) {
            alert('Packet not found');
            return;
        }

        // General information
        elements.detailId.textContent = packet.id;
        elements.detailTimestamp.textContent = Utils.formatTimestamp(packet.timestamp);
        elements.detailProtocol.textContent = Utils.formatProtocol(packet.protocol);
        elements.detailDirection.textContent = Utils.formatDirection(packet.direction);
        elements.detailSize.textContent = Utils.formatBytes(packet.size);

        // Connection information
        elements.detailSourceIp.textContent = packet.source_ip;
        elements.detailSourcePort.textContent = packet.source_port;
        elements.detailDestIp.textContent = packet.dest_ip;
        elements.detailDestPort.textContent = packet.dest_port;

        // Process information
        if (packet.process) {
            elements.detailPid.textContent = packet.process.pid;
            elements.detailProcessName.textContent = packet.process.name;
            elements.detailProcessPath.textContent = packet.process.path;
        } else {
            elements.detailPid.textContent = 'N/A';
            elements.detailProcessName.textContent = 'Unknown';
            elements.detailProcessPath.textContent = 'N/A';
        }

        // Headers
        if (packet.headers && packet.headers.length > 0) {
            elements.headersSection.style.display = 'block';
            elements.detailHeaders.innerHTML = packet.headers.map(header => `
                <div class="header-item">
                    <span class="header-name">${Utils.escapeHtml(header.name)}</span>
                    <span class="header-value">${Utils.escapeHtml(header.value)}</span>
                </div>
            `).join('');
        } else {
            elements.headersSection.style.display = 'none';
        }

        // Payload
        if (packet.payload) {
            elements.payloadSection.style.display = 'block';
            elements.detailPayload.textContent = Utils.formatPayload(packet.payload);
        } else {
            elements.payloadSection.style.display = 'none';
        }

        // Show modal
        elements.detailsModal.classList.add('active');
    } catch (error) {
        console.error('Failed to get packet details:', error);
        alert('Failed to get packet details: ' + error);
    }
}

function closeModal() {
    elements.detailsModal.classList.remove('active');
}

function togglePayloadDisplay(e) {
    if (e.target.checked) {
        elements.detailPayload.style.display = 'block';
    } else {
        elements.detailPayload.style.display = 'none';
    }
}

// Clear and Export
async function clearPackets() {
    console.log('Clear button clicked');
    if (!confirm('Are you sure you want to clear all captured packets?')) {
        console.log('Clear cancelled by user');
        return;
    }

    try {
        console.log('Calling API.clearPackets()...');
        await API.clearPackets();
        console.log('Packets cleared successfully');
        state.packets = [];
        state.processes.clear();
        state.selectedProcesses.clear();
        renderPackets();
        updateAppsList();
        updateStatistics();
    } catch (error) {
        console.error('Failed to clear packets:', error);
        alert('Failed to clear packets: ' + error);
    }
}

async function exportPackets() {
    console.log('Export button clicked');
    try {
        console.log('Calling API.exportPackets()...');
        const data = await API.exportPackets('json');
        console.log('Export data received, length:', data.length);
        
        // Create download link
        const blob = new Blob([data], { type: 'application/json' });
        const url = URL.createObjectURL(blob);
        const a = document.createElement('a');
        a.href = url;
        a.download = `network-packets-${new Date().toISOString().slice(0, 10)}.json`;
        document.body.appendChild(a);
        a.click();
        document.body.removeChild(a);
        URL.revokeObjectURL(url);
    } catch (error) {
        console.error('Failed to export packets:', error);
        alert('Failed to export packets: ' + error);
    }
}

// Initialize
async function init() {
    console.log('Initializing Network Monitor...');

    // Wait for Tauri to be ready
    if (!window.__TAURI__) {
        console.log('Waiting for Tauri API...');
        await new Promise(resolve => {
            const checkInterval = setInterval(() => {
                if (window.__TAURI__) {
                    console.log('Tauri API is now available');
                    clearInterval(checkInterval);
                    resolve();
                }
            }, 100);
        });
    } else {
        console.log('Tauri API is available');
    }

    initEventListeners();

    // Check initial monitoring status
    try {
        console.log('Checking initial monitoring status...');
        const monitoring = await API.isMonitoring();
        console.log('Monitoring status:', monitoring);
        state.isMonitoring = monitoring;
        updateMonitoringStatus();
        elements.startBtn.disabled = monitoring;
        elements.stopBtn.disabled = !monitoring;
    } catch (error) {
        console.error('Failed to check monitoring status:', error);
    }

    // Load existing packets
    try {
        const packets = await API.getAllPackets();
        state.packets = packets;
        packets.forEach(packet => {
            if (packet.process) {
                state.processes.add(packet.process.pid);
            }
        });
        renderPackets();
        updateAppsList();
        updateStatistics();
    } catch (error) {
        console.error('Failed to load existing packets:', error);
    }

    // Listen for new packets
    const unlistenPacket = await API.onNetworkPacket((packet) => {
        handleNewPacket(packet);
    });

    // Listen for monitoring status changes
    const unlistenStatus = await API.onMonitoringStatus((status) => {
        state.isMonitoring = status.status === 'running';
        updateMonitoringStatus();
        elements.startBtn.disabled = state.isMonitoring;
        elements.stopBtn.disabled = !state.isMonitoring;
    });

    // Listen for errors
    await API.onError((error) => {
        console.error('Error from backend:', error);
        alert('Error: ' + error);
    });

    console.log('Network Monitor initialized');
}

// Start the app
init().catch(error => {
    console.error('Failed to initialize Network Monitor:', error);
    alert('Failed to initialize application: ' + error.message);
});
