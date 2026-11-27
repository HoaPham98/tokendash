const fs = require('fs');
const zlib = require('zlib');
const path = require('path');

// Simple CRC32 table
const crcTable = [];
for (let n = 0; n < 256; n++) {
  let c = n;
  for (let k = 0; k < 8; k++) {
    c = (c & 1) ? (0xedb88320 ^ (c >>> 1)) : (c >>> 1);
  }
  crcTable[n] = c;
}

function crc32(buf) {
  let crc = 0xffffffff;
  for (let i = 0; i < buf.length; i++) {
    crc = crcTable[(crc ^ buf[i]) & 0xff] ^ (crc >>> 8);
  }
  return (crc ^ 0xffffffff) >>> 0;
}

function createChunk(type, data) {
  const len = data.length;
  const chunk = Buffer.alloc(12 + len);
  chunk.writeUInt32BE(len, 0);
  chunk.write(type, 4, 4, 'ascii');
  data.copy(chunk, 8);
  const crc = crc32(chunk.subarray(4, 8 + len));
  chunk.writeUInt32BE(crc, 8 + len);
  return chunk;
}

function generateIcon(width, height) {
  const rawData = Buffer.alloc(height * (1 + width * 4));
  let offset = 0;

  const cx = width / 2;
  const cy = height / 2;
  const rOuter = width * 0.45;
  const rInner = width * 0.38;

  for (let y = 0; y < height; y++) {
    rawData[offset++] = 0; // Filter: None
    for (let x = 0; x < width; x++) {
      const dx = x - cx;
      const dy = y - cy;
      const dist = Math.sqrt(dx * dx + dy * dy);

      // Base background: OLED dark #000000
      let r = 9, g = 9, b = 11, a = 255;

      // Squircle or rounded rect border glow
      const cornerR = width * 0.22;
      const qx = Math.max(0, Math.abs(x - cx) - (cx - cornerR));
      const qy = Math.max(0, Math.abs(y - cy) - (cy - cornerR));
      const qdist = Math.sqrt(qx * qx + qy * qy);

      // Border glow
      if (qdist > cornerR - 3 && qdist <= cornerR) {
        // Emerald border
        r = 16; g = 185; b = 129; a = 255;
      } else if (qdist > cornerR) {
        // Transparent outside squircle (iOS masks anyway, but nice for Android)
        r = 0; g = 0; b = 0; a = 0;
      }

      // Draw Lightning Bolt in center
      // Normalize coordinates to -1..1 relative to center
      const nx = (x - cx) / (width * 0.4);
      const ny = (y - cy) / (height * 0.4);

      // Lightning bolt polygon check
      // Points: (0.1, -0.85) -> (-0.45, 0.05) -> (-0.05, 0.05) -> (-0.25, 0.85) -> (0.45, -0.05) -> (0.05, -0.05) -> close
      function insideLightning(px, py) {
        // Upper triangle
        const inTop = (py >= -0.85 && py <= 0.08 && px >= (-0.55 * (py - 0.08) / -0.93 - 0.05) && px <= (0.15 - 0.2 * (py + 0.85)));
        // Lower triangle
        const inBot = (py >= -0.08 && py <= 0.85 && px >= (-0.25 + 0.3 * (py - 0.85)) && px <= (0.55 * (0.85 - py) / 0.93 + 0.05));
        return inTop || inBot;
      }

      if (a > 0 && insideLightning(nx, ny)) {
        // Bright Emerald & Mint Lightning Bolt
        const glow = 1.0 - Math.min(1.0, Math.abs(nx) * 1.5);
        r = Math.round(52 + 100 * glow);
        g = Math.round(211 + 44 * glow);
        b = Math.round(153 + 80 * glow);
      } else if (a > 0 && insideLightning(nx * 0.85, ny * 0.85)) {
        // Inner core glow
        r = 209; g = 250; b = 229;
      }

      rawData[offset++] = r;
      rawData[offset++] = g;
      rawData[offset++] = b;
      rawData[offset++] = a;
    }
  }

  const sig = Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]);

  const ihdr = Buffer.alloc(13);
  ihdr.writeUInt32BE(width, 0);
  ihdr.writeUInt32BE(height, 4);
  ihdr[8] = 8; // 8-bit
  ihdr[9] = 6; // RGBA
  ihdr[10] = 0; // compression
  ihdr[11] = 0; // filter
  ihdr[12] = 0; // interlace

  const ihdrChunk = createChunk('IHDR', ihdr);
  const compressed = zlib.deflateSync(rawData);
  const idatChunk = createChunk('IDAT', compressed);
  const iendChunk = createChunk('IEND', Buffer.alloc(0));

  return Buffer.concat([sig, ihdrChunk, idatChunk, iendChunk]);
}

const staticDir = path.join(__dirname, '..', 'static');
const buildDir = path.join(__dirname, '..', 'build');

const sizes = [
  { name: 'apple-touch-icon.png', size: 180 },
  { name: 'icon-192.png', size: 192 },
  { name: 'icon-512.png', size: 512 },
  { name: 'favicon.png', size: 64 },
];

for (const s of sizes) {
  const buf = generateIcon(s.size, s.size);
  fs.writeFileSync(path.join(staticDir, s.name), buf);
  if (fs.existsSync(buildDir)) {
    fs.writeFileSync(path.join(buildDir, s.name), buf);
  }
  console.log(`Generated ${s.name} (${s.size}x${s.size}) - ${buf.length} bytes`);
}
