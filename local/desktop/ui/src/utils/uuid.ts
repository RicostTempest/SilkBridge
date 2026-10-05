function fallbackRandomHex(length: number) {
  let value = '';
  while (value.length < length) {
    value += Math.floor(Math.random() * 0xffffffff).toString(16).padStart(8, '0');
  }
  return value.slice(0, length);
}

function randomHex(length: number) {
  if (typeof globalThis.crypto?.getRandomValues === 'function') {
    const bytes = new Uint8Array(Math.ceil(length / 2));
    globalThis.crypto.getRandomValues(bytes);
    return Array.from(bytes, (byte) => byte.toString(16).padStart(2, '0')).join('').slice(0, length);
  }
  return fallbackRandomHex(length);
}

export function createUuid() {
  if (typeof globalThis.crypto?.randomUUID === 'function') {
    return globalThis.crypto.randomUUID();
  }

  const segments = [
    randomHex(8),
    randomHex(4),
    `4${randomHex(3)}`,
    `${((parseInt(randomHex(2), 16) & 0x3f) | 0x80).toString(16).padStart(2, '0')}${randomHex(2)}`,
    randomHex(12)
  ];
  return segments.join('-');
}
