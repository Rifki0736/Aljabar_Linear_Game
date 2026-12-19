// Urutan baris berdasarkan arah gerakan.
const rows = [
  [3, 4, 5],
  [2, 0, 6],
  [1, 0, 7]
];

const frameMs = 90;

// Pemilihan sprite berdasarkan status kemenangan.
const spriteFiles = {
  false: 'babi.png',
  true: 'manusia.png'
};

const sheets = new Map();

function getSheet(isWinning = false) {
  const file = spriteFiles[Boolean(isWinning)];

  if (!sheets.has(file) && typeof Image !== 'undefined') {
    const image = new Image();

    image.src = new URL(
      `./sprites/${file}`,
      import.meta.url
    ).href;

    sheets.set(file, image);
  }

  return sheets.get(file);
}

// Membuat karakter dengan parameter scale opsional (default: 0.7).
export function createPenjinak(isWinning = false, scale = 0.7) {
  getSheet(isWinning);

  return {
    row: 0,
    started: 0,
    until: -Infinity,
    isWinning: Boolean(isWinning),
    scale
  };
}

// Mengubah sprite karakter.
export function setPenjinakWinning(actor, isWinning) {
  actor.isWinning = Boolean(isWinning);
  getSheet(actor.isWinning);
}

// Mengubah ukuran (scale) karakter.
export function setPenjinakScale(actor, scale) {
  actor.scale = scale;
}

export function stepPenjinak(
  actor,
  dx,
  dy,
  moved,
  now = performance.now()
) {
  if (!dx && !dy) return;

  actor.row = rows[Math.sign(dy) + 1][Math.sign(dx) + 1];

  if (moved && now >= actor.until) {
    actor.started = now;
  }

  actor.until = moved ? now + frameMs * 4 : -Infinity;
}

// Menggambar karakter.
export function drawPenjinak(
  ctx,
  actor,
  footX,
  footY,
  now = performance.now(),
  scale = actor.scale ?? 1
) {
  // Bayangan ikut diskalakan dari titik tumpu kaki
  ctx.fillStyle = '#283e4055';
  ctx.fillRect(
    footX - 7 * scale,
    footY - 2 * scale,
    14 * scale,
    3 * scale
  );

  const sheet = getSheet(actor.isWinning);

  if (!sheet?.complete || !sheet.naturalWidth) return;

  const elapsed = Math.max(0, now - actor.started);

  const frame = now < actor.until
    ? (1 + Math.floor(elapsed / frameMs)) % 4
    : 0;

  const drawWidth = 32 * scale;
  const drawHeight = 36 * scale;

  ctx.drawImage(
    sheet,
    frame * 32,
    actor.row * 36,
    32,
    36,
    footX - 16 * scale,
    footY - 33 * scale,
    drawWidth,
    drawHeight
  );
}