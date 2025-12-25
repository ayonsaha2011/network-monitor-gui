/**
 * Utility functions for the network monitor
 */

/**
 * Format bytes to human-readable string
 */
export function formatBytes(bytes, decimals = 2) {
    if (bytes === 0) return '0 Bytes';

    const k = 1024;
    const dm = decimals < 0 ? 0 : decimals;
    const sizes = ['Bytes', 'KB', 'MB', 'GB', 'TB'];

    const i = Math.floor(Math.log(bytes) / Math.log(k));

    return parseFloat((bytes / Math.pow(k, i)).toFixed(dm)) + ' ' + sizes[i];
}

/**
 * Format timestamp to local time string
 */
export function formatTimestamp(timestamp) {
    const date = new Date(timestamp);
    return date.toLocaleTimeString() + ' ' + date.toLocaleDateString();
}

/**
 * Format protocol to display string
 */
export function formatProtocol(protocol) {
    const normalized = String(protocol).toLowerCase();
    const protocols = {
        tcp: 'TCP',
        udp: 'UDP',
        icmp: 'ICMP',
        unknown: 'UNKNOWN'
    };
    return protocols[normalized] || String(protocol).toUpperCase();
}

/**
 * Format direction to display string
 */
export function formatDirection(direction) {
    const normalized = String(direction).toLowerCase();
    const directions = {
        incoming: 'Incoming',
        outgoing: 'Outgoing',
        unknown: 'Unknown'
    };
    return directions[normalized] || String(direction);
}

/**
 * Get protocol class for styling
 */
export function getProtocolClass(protocol) {
    const normalized = String(protocol).toLowerCase();
    const classes = {
        tcp: 'protocol-tcp',
        udp: 'protocol-udp',
        icmp: 'protocol-icmp',
        unknown: ''
    };
    return classes[normalized] || '';
}

/**
 * Get direction class for styling
 */
export function getDirectionClass(direction) {
    const normalized = String(direction).toLowerCase();
    const classes = {
        incoming: 'direction-incoming',
        outgoing: 'direction-outgoing',
        unknown: ''
    };
    return classes[normalized] || '';
}

/**
 * Convert hex string to ASCII representation
 */
export function hexToAscii(hex) {
    let ascii = '';
    for (let i = 0; i < hex.length; i += 2) {
        const code = parseInt(hex.substr(i, 2), 16);
        if (code >= 32 && code <= 126) {
            ascii += String.fromCharCode(code);
        } else {
            ascii += '.';
        }
    }
    return ascii;
}

/**
 * Format payload for display (hex + ASCII)
 */
export function formatPayload(hex) {
    if (!hex) return '';

    let result = '';
    for (let i = 0; i < hex.length; i += 32) {
        const hexLine = hex.substr(i, 32);
        const offset = (i / 2).toString(16).padStart(8, '0');
        
        // Format hex part
        let hexPart = '';
        for (let j = 0; j < hexLine.length; j += 2) {
            hexPart += hexLine.substr(j, 2) + ' ';
            if ((j / 2 + 1) % 8 === 0) hexPart += ' ';
        }
        
        // ASCII part
        const asciiPart = hexToAscii(hexLine);
        
        result += `${offset}  ${hexPart.padEnd(50)} |${asciiPart}|\n`;
    }
    
    return result;
}

/**
 * Debounce function
 */
export function debounce(func, wait) {
    let timeout;
    return function executedFunction(...args) {
        const later = () => {
            clearTimeout(timeout);
            func(...args);
        };
        clearTimeout(timeout);
        timeout = setTimeout(later, wait);
    };
}

/**
 * Throttle function
 */
export function throttle(func, limit) {
    let inThrottle;
    return function(...args) {
        if (!inThrottle) {
            func.apply(this, args);
            inThrottle = true;
            setTimeout(() => inThrottle = false, limit);
        }
    };
}

/**
 * Escape HTML to prevent XSS
 */
export function escapeHtml(text) {
    const div = document.createElement('div');
    div.textContent = text;
    return div.innerHTML;
}

/**
 * Get process name from path
 */
export function getProcessName(path) {
    const parts = path.split(/[/\\]/);
    return parts[parts.length - 1] || path;
}

/**
 * Truncate string to max length
 */
export function truncate(str, maxLength) {
    if (str.length <= maxLength) return str;
    return str.substr(0, maxLength - 3) + '...';
}
