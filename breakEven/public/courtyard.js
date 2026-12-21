import {
  createPenjinak,
  setPenjinakWinning,
  stepPenjinak,
  drawPenjinak
} from './penjinak.js';
const TILE = 16;
const COLUMNS = 48;
const ROWS = 32;
const WIDTH = 240;
const HEIGHT = 160;
const SPAWN = [8, 24];
const STAIRS = { x: 36, y: 8 };
const SIGNPOST = { x: 34, y: 9, type: 'signpost' };

const VECTOR_SPAWNS = [
  { id: 0, x: 4,  y: 4 },
  { id: 1, x: 9, y: 15 },
  { id: 2, x: 5, y: 28 },
  { id: 3, x: 15, y: 10 }
];

const BRIDGE = {
  x: 36,
  startY: 19,
  endY: 20
};

const BRIDGE_BUILD_MS = 1200;

function isBridgeTile(x, y) {
  return x === BRIDGE.x
    && y >= BRIDGE.startY
    && y <= BRIDGE.endY;
}

export const NPCS = [
  {
    name: 'Trainer',
    sprite: 'tella',
    x: 26,
    y: 14,
    scale: 1.2,
    dialogue: [
      'Selamat datang, pengelana.',
      'Menara ini menyimpan berbagai rahasia aljabar linear.',
      'Selesaikan setiap tantangan untuk membuktikan kemampuanmu.'
    ]
  },
  {
    name: 'Penjaga Lumut',
    sprite: 'bing',
    x: 10,
    y: 23,
    scale: 1.3,
    dialogue: [
      'Empat kristal vektor tersebar di pelataran ini.',
      'Namun, tidak semua pasangan vektor dapat membentuk basis.',
      'Pilihlah dua vektor yang bebas linear.'
    ]
  },
  // {
  //   name: 'Arwah Embun',
  //   sprite: 'ghost',
  //   x: 38,
  //   y: 18,
  //   scale: 1,
  //   bob: true,
  //   dialogue: [
  //     'Dahulu, sebuah jembatan menghubungkan kedua sisi jurang.',
  //     'Jembatan itu hanya dapat dibangun kembali dengan kekuatan kombinasi linear.',
  //     'Temukan koordinat yang tepat untuk memulihkannya.'
  //   ]
  // },
  // {
  //   name: 'Pengelana Senja',
  //   sprite: 'adventurer',
  //   x: 10,
  //   y: 24,
  //   scale: 1,
  //   dialogue: [
  //     'Konon, tiga kristal tersimpan di laboratorium bawah tanah.',
  //     'Siapa pun yang berhasil mengumpulkan ketiganya akan memperoleh kekuatan seorang raja.'
  //   ]
  // }
];

// Kompatibilitas dengan mekanisme map lama.
const encounters = NPCS;

export const encounterNames = Object.freeze(
  NPCS.map(npc => npc.name)
);

const terrain = Array.from({ length: ROWS }, () => Array(COLUMNS).fill('lawn'));
const scenery = [SIGNPOST];

function paint(kind, left, top, right, bottom) {
  for (let y = top; y <= bottom; y++) terrain[y].fill(kind, left, right + 1);
}

function at(x, y) {
  return terrain[y]?.[x] ?? 'edge';
}

// Clearings and paths link the tower, west grove, flower meadow and pond.
// paint('tall', 6, 8, 15, 14);
// paint('tall', 4, 11, 8, 15);
// paint('tall', 31, 19, 44, 26);
// paint('tall', 34, 17, 44, 24);
// paint('tall', 32, 25, 40, 28);
// paint('flowers', 6, 22, 16, 26);
// paint('flowers', 8, 27, 13, 28);
// paint('flowers', 28, 10, 31, 13);
//paint('flowers', 32, 6, 38, 8);

//jalan tanah
paint('path', 36, 12, 37,16);
paint('path', 35, 17, 37, 18);
paint('path', 31, 15, 35, 16);
paint('path', 29, 7, 31, 8);
paint('path', 29, 9, 30, 14);
paint('path', 30, 14, 31, 15);
paint('path', 38, 13, 44, 14);
paint('path', 43, 4, 44, 12);
paint('path', 36, 2, 44, 3);
// paint('path', 32, 9, 40, 10);
// paint('path', 39, 10, 40, 18);
// paint('path', 37, 17, 40, 18);
// paint('path', 29, 16, 30, 25);
// paint('path', 23, 24, 31, 25);
// paint('path', 30, 25, 33, 26);

paint('stone', 32, 7, 32, 9);
paint('stone', 33, 6, 33, 10);
paint('stone', 34, 8, 39, 11);
paint('stone', 41, 7, 41, 9);
paint('stone', 40, 6, 40, 10);
paint('tower', 34, 4, 39, 7);
scenery.push({ x: 34, y: 3, type: 'tower' });

// const pondBanks = [[21,45], [21,45]];
// pondBanks.forEach(([left, right], row) => paint('water', left, 19 + row, right, 19 + row));
paint('water', 21, 19, 45, 20);
paint('water', 21, 2, 22, 18);

function tree(x, y) {
  paint('tree', x, y, x, y);
  scenery.push({ x, y, type: 'tree' });
}

// A continuous treeline frames the map, with a few trunks set into the clearing.
for (let x = 1; x < COLUMNS - 1; x++) {
  tree(x, 1);
  // if (x % 3 === 1) tree(x, 2);
  tree(x, ROWS-1);
}

for (let x = 23; x <= 24; x++) {
  for (let y = 2; y <= 18; y++) {
    tree(x, y);
  }
}

for (let y = 17; y <= 18; y++) {
  for (let x = 25; x <= 45; x++) {
    if (x < 35 || x > 37) {
      tree(x, y);
    }
  }
}

for (let y = 2; y < ROWS - 1; y++) {
  tree(1, y);
  tree(46, y);
  // if (y % 4 === 0) tree(2, y);
  // if (y % 4 === 2) tree(45, y);
}
const mazeRows = [
  '................#', // y=2  (atas terbuka, kanan tutup)
  '.#.#..#..#.#..#.#', // y=3
  '.#.#..#..#.#..#.#', // y=4
  '.#....#....#....#', // y=5  (dead-end 1)
  '.####.#.##.#.####', // y=6
  '......#..#......#', // y=7
  '.##.#.##.##.#.##.', // y=8
  '.##.#.......#.##.', // y=9
  '....#.#####.#....', // y=10
  '.##.#.#...#.#.##.', // y=11 (dead-end 2)
  '.##...#...#...##.', // y=12
  '.####.#####.####.', // y=13
  '......#...#...##.', // y=14
  '.##.#.#.#.#.#.##.', // y=15
  '.##.#...#...#.##.', // y=16
  '....#.#####.#.##.', // y=17
  '.##.#.......#.##.', // y=18 (dead-end 3)
  '.##.#.#####.#.##.', // y=19
  '......#...#...##.', // y=20
  '.####.#.#.#.#####', // y=21
  '......#...#.....#', // y=22
  '................#', // y=23 (zona aman 3x3 spawn: x=7..9, y=23..25)
  '................#', // y=24
  '................#', // y=25 (exit terbuka di x=18, y=25)
  '.####.#.###.#.###', // y=26
  '......#...#.....#', // y=27
  '.##.#.###.###.#.#', // y=28
  '.##.#...........#', // y=29 (dead-end 4)
  '................#', // y=30 (bawah terbuka, kanan tutup)
];

const mazeTrees = [];
for (let i = 0; i < mazeRows.length; i++) {
  const y = 2 + i;
  const row = mazeRows[i];
  for (let j = 0; j < row.length; j++) {
    const x = 2 + j;
    if (row[j] === '#') {
      mazeTrees.push([x, y]);
    }
  }
}

for (const [x, y] of mazeTrees) {
  tree(x, y);
}

for (const [x, y] of [[38, 15], [35, 14], [42, 12], [29, 15],[42,4],[31,9],]) {
  scenery.push({ x, y, type: 'lantern' });
}

for (const [id, encounter] of encounters.entries()) {
  scenery.push({ ...encounter, type: 'actor', id });
}

function canEnter(x, y, bridgeReady = false) {
  const terrainType = at(x, y);

  return (
    x > 0 &&
    x < COLUMNS - 1 &&
    y > 0 &&
    y < ROWS - 1 &&

    !['tower', 'tree',].includes(terrainType) &&

    (
      terrainType !== 'water' ||
      (bridgeReady && isBridgeTile(x, y))
    ) &&

    (x !== SIGNPOST.x || y !== SIGNPOST.y) &&

    !encounters.some(
      npc => npc.x === x && npc.y === y
    )
  );
}

const grassColors = ['#354a45', '#3d534c', '#304343', '#445a51'];
const pathColors = ['#3a334a', '#413954', '#352e45', '#3d354f'];
const stoneColors = ['#4a4365', '#5a527b', '#3f3857', '#4e4669'];

function rect(ctx, color, x, y, w, h) {
  ctx.fillStyle = color;
  ctx.fillRect(x, y, w, h);
}

function drawGround(ctx, tx, ty, time) {
  const kind = at(tx, ty);
  const x = tx * TILE;
  const y = ty * TILE;
  const seed = (Math.imul(tx + 1, 73856093) ^ Math.imul(ty + 1, 19349663)) >>> 0;
  const variant = seed % 4;
  const fleckX = x + 3 + ((seed >>> 5) % 8);
  const fleckY = y + 3 + ((seed >>> 12) % 9);
  const isStairTile = ty === STAIRS.y && (tx === STAIRS.x || tx === STAIRS.x + 1);
  
  if (isStairTile) {
    const isLeft = tx === STAIRS.x;

    // Bingkai batu gelap & ambang pintu bawah tanah
    rect(ctx, '#1b1629', x, y, 16, 16);
    rect(ctx, '#090612', x + (isLeft ? 2 : 0), y + 1, 14, 14);

    // Dinding samping luar (kiri di STAIRS.x, kanan di STAIRS.x + 1)
    if (isLeft) {
      rect(ctx, '#38304d', x, y, 2, 16);
      rect(ctx, '#8b6bb1', x, y, 2, 2); // aksen pilar ungu redup
    } else {
      rect(ctx, '#2b243d', x + 14, y, 2, 16);
      rect(ctx, '#8b6bb1', x + 14, y, 2, 2);
    }

    // Lengkung atas yang menyambung di tengah
    rect(ctx, '#2d2540', x, y, 16, 2);
    rect(ctx, '#362c57', x + (isLeft ? 3 : 0), y + 2, 13, 2);

    // Anak tangga menurun (memanjang dari kiri ke kanan)
    for (let step = 0; step < 4; step++) {
      const sy = y + 5 + step * 2;
      const sx = isLeft ? x + 2 : x;
      const sw = isLeft ? 14 : 14;
      rect(ctx, ['#262038', '#372e4f', '#4b3f6b', '#65568c'][step], sx, sy, sw, 2);
      rect(ctx, '#110d1d', sx, sy + 1, sw, 1);
    }

    // Pendaran void tipis di dasar tangga + garis sambungan tengah
    rect(ctx, '#1b0f33', x + (isLeft ? 4 : 0), y + 13, 12, 2);
    rect(ctx, '#5c3aa3', x + (isLeft ? 14 : 0), y + 5, 2, 8);
    return;
  }

  if (kind === 'water') {
    // Inti jurang jauh lebih pekat
    rect(ctx, '#050409', x, y, 16, 16);
    rect(ctx, '#090712', x + 1, y + 1, 14, 14);

    // Tepi menjorok (overhang) di sisi yang bersentuhan dengan rumput/daratan
    const isGrassEdge = (col, row) => at(col, row) === 'grass' || at(col, row) === 'tall' || at(col, row) === 'flowers';
    if (at(tx, ty - 1) !== 'water') {
      const lip = isGrassEdge(tx, ty - 1) ? '#1c172b' : '#161224';
      rect(ctx, lip, x, y, 16, 2);          // bibir atas menjorok
      rect(ctx, '#040308', x, y + 2, 16, 3);  // bayangan jatuh di bawah bibir
      rect(ctx, '#0d091a', x + 1, y + 5, 14, 1);
    }
    if (at(tx, ty + 1) !== 'water') {
      rect(ctx, '#0c0917', x, y + 12, 16, 2);
      rect(ctx, '#030206', x, y + 14, 16, 2);
    }
    if (at(tx - 1, ty) !== 'water') {
      const lip = isGrassEdge(tx - 1, ty) ? '#191426' : '#130f20';
      rect(ctx, lip, x, y, 2, 16);          // tepi kiri menjorok
      rect(ctx, '#040308', x + 2, y, 3, 16);  // bayangan ke kanan
    }
    if (at(tx + 1, ty) !== 'water') {
      const lip = isGrassEdge(tx + 1, ty) ? '#141021' : '#0f0c1b';
      rect(ctx, lip, x + 14, y, 2, 16);
      rect(ctx, '#040308', x + 11, y, 3, 16);
    }

    // Animasi jurang tetap halus & tidak menyaingi border gelap
    const pulse = Math.floor(time / 460) + variant;
    const driftY = (pulse % 5) - 2;
    const riftX = x + 3 + ((seed >>> 4) % 8);
    const riftY = y + 6 + ((seed >>> 9) % 4);

    if (pulse % 3 !== 0) {
      rect(ctx, '#170f2b', riftX, riftY + driftY, 5, 2);
      rect(ctx, '#331c5c', riftX + 1, riftY + driftY, 2, 1);
    }
    if (variant === 2) {
      const sparkX = x + 4 + ((seed + pulse * 3) % 8);
      const sparkY = y + 12 - ((pulse + variant) % 6);
      rect(ctx, '#5c3aa3', sparkX, sparkY, 1, 1);
    }
    if (seed % 13 === 0) {
      rect(ctx, '#120b21', x + 5, y + 10, 6, 1);
      rect(ctx, '#6e49b8', x + 7, y + 10, 2, 1);
    }
    return;
  }

  if (kind === 'path') {
    rect(ctx, pathColors[variant], x, y, 16, 16);
    const hasPaving = (col, row) => ['path', 'stone', 'tower'].includes(at(col, row));
    if (!hasPaving(tx, ty - 1)) rect(ctx, '#584d6e', x, y, 16, 2);
    if (!hasPaving(tx, ty + 1)) rect(ctx, '#231e30', x, y + 14, 16, 2);
    if (!hasPaving(tx - 1, ty)) rect(ctx, '#584d6e', x, y, 2, 16);
    if (!hasPaving(tx + 1, ty)) rect(ctx, '#231e30', x + 14, y, 2, 16);
    rect(ctx, variant % 2 ? '#be9c6b' : '#f1d6a1', fleckX, fleckY, 2, 1);
    return;
  }

  if (kind === 'stone' || kind === 'tower') {
    // Bingkai luar batu plaza
    rect(ctx, '#292341', x, y, 16, 16);
    const isPlaza = (col, row) => ['stone', 'tower'].includes(at(col, row));

    // Border sisi yang berbatasan dengan area non-plaza
    if (!isPlaza(tx, ty - 1)) rect(ctx, '#4f4769', x, y, 16, 2);
    if (!isPlaza(tx, ty + 1)) rect(ctx, '#251f3a', x, y + 14, 16, 2);
    if (!isPlaza(tx - 1, ty)) rect(ctx, '#433c5c', x, y, 2, 16);
    if (!isPlaza(tx + 1, ty)) rect(ctx, '#2c2546', x + 14, y, 2, 16);

    // Ubin batu tengah + bevel gelap-terang
    rect(ctx, stoneColors[variant], x + 2, y + 2, 12, 12);
    rect(ctx, '#5a5078', x + 2, y + 2, 12, 1);
    rect(ctx, '#403467', x + 3, y + 13, 11, 1);

    // Aksentuasi lumut/retakan pucat samar di ambang depan tower
    if (ty === 16 && (tx === 23 || tx === 24)) {
      rect(ctx, '#463b5e', x + (tx === 23 ? 10 : 2), y + 4, 4, 8);
      rect(ctx, '#243638', x + (tx === 23 ? 11 : 3), y + 6, 2, 4);
    }
    return;
  }

  const dense = kind === 'tall';
  rect(ctx, dense ? '#343a31' : grassColors[variant], x, y, 16, 16);
  if (dense || seed % 7 === 0) {
    const sway = (Math.floor(time / 200) + variant) % 4 === 0 ? 1 : 0;
    rect(ctx, '#413169', fleckX, fleckY, 3, 3);
    rect(ctx, '#667953', fleckX + (dense ? sway : 0), fleckY - 1, 1, 2);
    if (dense) {
      rect(ctx, '#2b253d', x + 3, y + 12, 5, 2);
      rect(ctx, '#3b3252', x + 3 + sway, y + 9, 1, 3);
      rect(ctx, '#4d3f6b', x + 6 + sway, y + 10, 1, 2);
    }
  }
  if ((kind === 'flowers' || kind === 'flower') && variant !== 0) {
    // Bayangan tipis di bawah tulang/tengkorak
    rect(ctx, '#0b0814', fleckX, fleckY + 4, 6, 1);

    if (variant === 1 || variant === 3) {
      // Tengkorak sederhana (kubah + rahang + 2 mata)
      rect(ctx, '#9f96ad', fleckX + 1, fleckY, 4, 3);
      rect(ctx, '#c8c0d4', fleckX + 2, fleckY, 2, 1);
      rect(ctx, '#6e657d', fleckX + 2, fleckY + 3, 2, 1);
      rect(ctx, '#140f21', fleckX + 1, fleckY + 1, 1, 1);
      rect(ctx, '#140f21', fleckX + 4, fleckY + 1, 1, 1);
    } else {
      // Tulang menyilang/memanjang sederhana
      rect(ctx, '#8b8299', fleckX, fleckY + 1, 6, 2);
      rect(ctx, '#bdb4cc', fleckX + 1, fleckY + 1, 4, 1);
      rect(ctx, '#aba2b8', fleckX - 1, fleckY, 2, 2);
      rect(ctx, '#aba2b8', fleckX + 5, fleckY + 2, 2, 2);
    }

    if (variant === 3) {
      // Fragmen tulang kecil di samping
      rect(ctx, '#8b8299', x + 11, y + 5, 3, 1);
      rect(ctx, '#bdb4cc', x + 12, y + 5, 1, 1);
    }
  }
}

function drawTree(ctx, x, y, lighter) {
  // Bayangan dasar & tanah berkabut gelap
  rect(ctx, '#161321', x - 3, y + 9, 22, 5);
  rect(ctx, '#241e33', x - 1, y + 10, 18, 2);

  // Batang pohon mati/lapuk & akar menjalar
  rect(ctx, '#1b1724', x + 4, y + 1, 8, 12);
  rect(ctx, '#352e45', x + 6, y + 2, 4, 10);
  rect(ctx, '#251e30', x + 1, y + 7, 4, 4);
  rect(ctx, '#251e30', x + 11, y + 6, 5, 5);
  rect(ctx, '#564d6b', x + 7, y + 4, 1, 7);

  // Kanopi tipis & tidak rata (siluet ranting mati)
  rect(ctx, '#181426', x - 2, y - 9, 19, 13);
  rect(ctx, '#181426', x + 2, y - 14, 11, 19);
  rect(ctx, '#181426', x - 4, y - 4, 24, 6);
  rect(ctx, '#28203d', x - 1, y - 11, 15, 11);
  rect(ctx, '#28203d', x + 4, y - 13, 7, 13);

  // Ranting mencuat ke samping & atas
  rect(ctx, '#3b2f57', x - 4, y - 6, 5, 2);
  rect(ctx, '#3b2f57', x + 15, y - 8, 5, 2);
  rect(ctx, '#3b2f57', x + 8, y - 16, 2, 4);

  // Dedaunan layu / pendaran hantu (tergantung `lighter`)
  const leaves = lighter ? '#4e3578' : '#33284d';
  const highlight = lighter ? '#9b6bff' : '#5e4a82';
  rect(ctx, leaves, x, y - 8, 13, 6);
  rect(ctx, leaves, x + 4, y - 11, 7, 9);
  rect(ctx, highlight, x + 2, y - 9, 4, 2);
  rect(ctx, highlight, x + 11, y - 5, 2, 1);
  rect(ctx, '#243a3a', x + 14, y - 2, 4, 2); // lumut pucat samar

  // Mata hantu kecil di batang saat `lighter` aktif
  if (lighter) {
    rect(ctx, '#120d1c', x + 5, y + 4, 6, 3);
    rect(ctx, '#e0aaff', x + 6, y + 5, 1, 1);
    rect(ctx, '#e0aaff', x + 9, y + 5, 1, 1);
  }
}

function drawTower(ctx, X, Y) {
  // Jika badan utama kastil (lebar ~96px, tinggi ~80px) ingin berpusat di area tower (34..39, 5..7)
  // atau tepat menempel di pojok (X, Y):
  const x = X * TILE;
  const y = Y * TILE;
  const put = (color, dx, dy, w, h) => rect(ctx, color, x + dx, y + dy, w, h);

  // Bayangan dasar & tanah (menjaga lebar/tinggi asli)
  put('#12101a', -6, 76, 108, 4);
  put('#1d1b29', 0, 73, 96, 4);

  // Badan kastil utama (gelap kebiruan/keunguan)
  put('#151420', 18, 22, 60, 55);
  put('#252336', 20, 24, 56, 52);
  put('#312e45', 24, 24, 42, 48);
  put('#1c1a29', 66, 24, 10, 50);

  // Tekstur bata gelap pada dinding tengah
  for (let row = 28; row < 72; row += 6) {
    put('#171622', 20, row, 56, 1);
    const startCol = (row / 6) % 2 === 0 ? 23 : 29;
    for (let col = startCol; col < 74; col += 11) {
      put('#3d3a54', col, row - 4, 1, 4);
    }
  }

  // Merlon & pagar besi di atap tengah
  put('#161421', 17, 19, 62, 6);
  put('#37344d', 19, 20, 58, 3);
  for (const bx of [18, 28, 38, 48, 58, 68, 76]) {
    put('#262338', bx, 16, 4, 5);
    put('#5a5478', bx + 1, 16, 1, 2);
  }
  for (const sx of [23, 25, 33, 35, 62, 64, 71, 73]) {
    put('#4b4766', sx, 13, 1, 7);
    put('#8b78b8', sx, 12, 1, 2);
  }

  // Orb & sabit gelap di puncak tengah
  put('#241d38', 41, 16, 14, 5);
  put('#3c2d5e', 40, 13, 3, 5);
  put('#3c2d5e', 53, 13, 3, 5);
  put('#181326', 43, 9, 10, 9);
  put('#6f42c1', 45, 10, 6, 6);
  put('#c792ea', 46, 11, 2, 2);

  // Menara kiri & kanan + atap kerucut + api ungu
  for (const side of [0, 77]) {
    // Badan menara
    put('#151420', side, 25, 19, 52);
    put('#29273d', side + 2, 26, 15, 49);
    put('#393652', side + 2, 26, 4, 48);
    put('#1c1a29', side + 13, 26, 4, 49);

    // Mahkota menara (machicolation)
    put('#171524', side - 2, 22, 23, 6);
    put('#3a3754', side - 1, 23, 21, 2);
    for (let mx = side - 1; mx < side + 19; mx += 4) {
      put('#12101c', mx, 26, 2, 2);
    }

    // Atap kerucut ungu gelap
    put('#24193d', side + 1, 19, 17, 4);
    put('#2e204d', side + 3, 15, 13, 5);
    put('#3b2861', side + 5, 11, 9, 5);
    put('#4b3378', side + 7, 8, 5, 4);
    put('#24193d', side + 13, 15, 4, 6);

    // Api ungu di ujung menara
    put('#5e35b1', side + 8, 5, 3, 4);
    put('#9c4dcc', side + 9, 2, 2, 4);
    put('#e0aaff', side + 9, 0, 1, 2);

    // Jendela bercahaya ungu di menara
    put('#1b1629', side + 6, 37, 7, 14);
    put('#6a2c91', side + 7, 38, 5, 12);
    put('#b565ff', side + 8, 39, 3, 9);
    put('#f3d9ff', side + 9, 41, 1, 4);

    // Celah panah bawah
    put('#12101b', side + 8, 59, 3, 8);
    put('#3b3754', side + 8, 66, 3, 1);
  }

  // Jendela kaca patri di tengah atas
  put('#191726', 43, 30, 10, 14);
  put('#35314d', 44, 31, 8, 12);
  put('#8e44ad', 45, 32, 6, 10);
  put('#5eead4', 46, 34, 2, 2);
  put('#fde047', 48, 36, 2, 2);
  put('#c084fc', 46, 38, 4, 3);

  // Celah jendela kecil mengapit kaca patri
  for (const wx of [31, 61]) {
    put('#161421', wx, 33, 5, 10);
    put('#2d2a42', wx + 1, 34, 3, 8);
    put('#565078', wx + 1, 41, 3, 2);
  }

  // Banner ungu bermotif mata di kiri & kanan gerbang
  for (const bx of [27, 60]) {
    put('#4a3b2c', bx - 1, 46, 11, 2); // batang gantung
    put('#332154', bx, 48, 9, 14);
    put('#4b317a', bx + 1, 49, 7, 12);
    put('#24163d', bx, 62, 3, 3);
    put('#24163d', bx + 6, 62, 3, 3);
    // Ikon mata sederhana
    put('#c49bff', bx + 2, 54, 5, 2);
    put('#1c1130', bx + 4, 54, 1, 2);
  }

  // Gerbang lengkung & jeruji dengan pendaran ungu-hijau
  put('#191724', 37, 48, 22, 29);
  put('#36324d', 39, 50, 18, 27);
  put('#161124', 41, 52, 14, 25);
  put('#5b21b6', 42, 54, 12, 22); // glow ungu
  put('#2e6f5e', 49, 64, 5, 12);  // aksen hijau samar di bawah
  put('#120f1c', 42, 53, 12, 4);

  // Jeruji besi vertikal & kunci tengah
  for (let gx = 42; gx <= 53; gx += 2) {
    put('#242133', gx, 53, 1, 24);
  }
  put('#4b4663', 47, 64, 3, 4);
}

function drawLantern(ctx, x, y) {
  rect(ctx, '#6b8068', x + 4, y + 11, 9, 3);
  rect(ctx, '#738c84', x + 5, y + 10, 7, 3);
  rect(ctx, '#526b64', x + 7, y + 3, 3, 8);
  rect(ctx, '#4e6861', x + 5, y, 7, 6);
  rect(ctx, '#e8c881', x + 6, y + 1, 5, 4);
  rect(ctx, '#fff0ad', x + 7, y + 1, 2, 3);
  rect(ctx, '#48665c', x + 6, y - 2, 5, 2);
}

function drawSignpost(ctx, x, y, image) {
  if (image?.complete && image.naturalWidth) {
    ctx.drawImage(image, x - 8, y - 4);
  } else {
    rect(ctx, '#644433', x + 6, y + 6, 5, 9);
    rect(ctx, '#395b61', x - 7, y - 2, 30, 10);
  }
}

function drawActor(ctx, actor, image, time) {
  const x = actor.x * TILE;
  const y = actor.y * TILE;

  const bob = actor.bob
    ? Math.round(Math.sin(time / 250) * 2)
    : 0;

  // Tampilan sementara jika sprite belum dimuat.
  if (!image?.complete || !image.naturalWidth) {
    rect(ctx, '#d9a965', x + 4, y + 5, 8, 10);
    return;
  }

  // Area sprite yang akan digambar.
  const frame = actor.frame || {
    x: 0,
    y: 0,
    w: image.naturalWidth,
    h: image.naturalHeight
  };

  const scale = actor.scale ?? 1;

  const ratio = Math.min(
    (TILE * scale) / frame.w,
    (TILE * 1.5 * scale) / frame.h
  );

  const drawWidth = Math.max(
    1,
    Math.round(frame.w * ratio)
  );

  const drawHeight = Math.max(
    1,
    Math.round(frame.h * ratio)
  );

  // Sprite berada di tengah petak.
  const drawX = Math.round(
    x + TILE / 2 - drawWidth / 2
  );

  // Bagian bawah sprite berada di dekat kaki karakter.
  const drawY =
    y + TILE - 2 - drawHeight - bob;

  ctx.save();

  ctx.imageSmoothingEnabled = false;

  ctx.drawImage(
    image,

    frame.x,
    frame.y,
    frame.w,
    frame.h,

    drawX,
    drawY,
    drawWidth,
    drawHeight
  );

  ctx.restore();
}

function cameraOffset(tile, anchor, viewport, mapTiles) {
  return Math.min(Math.max(tile * TILE + TILE / 2 - anchor, 0), mapTiles * TILE - viewport);
}

export class Courtyard {
  constructor(canvas) {
    canvas.width = WIDTH;
    canvas.height = HEIGHT;
    this.ctx = canvas.getContext('2d');
    this.ctx.imageSmoothingEnabled = false;
    this.player = { x: SPAWN[0], y: SPAWN[1], sprite: 'penjinak', actor: createPenjinak() };
    this.vectorCatalog = [];
    this.vectorIds = new Set();

    this.bridgeOpen = false;
    this.bridgeBuiltAt = null;

    this.sprites = {};
    if (typeof Image !== 'undefined') {
      for (const name of new Set([
        'tombstone',
        ...NPCS.map(npc => npc.sprite)
      ])) {
        const image = new Image();
        image.src = new URL(`./sprites/${name}.png`, import.meta.url).href;
        this.sprites[name] = image;
      }
    }
  }

  setRank(rank) {
    setPenjinakWinning(this.player.actor, rank === 'raja');
  }

  setVectorCatalog(items) {
    this.vectorCatalog = items;
  }

  // Memperbarui progres dari respons backend.
  setVectorProgress(data, animate = false) {
    this.vectorIds = new Set(data.vector_ids || []);

    const wasOpen = this.bridgeOpen;

    this.bridgeOpen = data.bridge_open === true;

    if (!this.bridgeOpen) {
      this.bridgeBuiltAt = null;
    } else if (!wasOpen) {
      this.bridgeBuiltAt = animate
        ? performance.now()
        : null;
    }
  }

  // Mengambil data vektor yang dimiliki pemain.
  vectorInventory() {
    return this.vectorCatalog.filter(
      item => this.vectorIds.has(item.id)
    );
  }

  // Memeriksa apakah pemain berada di atas item vektor.
  vectorAtPlayer() {
    const spawn = VECTOR_SPAWNS.find(
      item =>
        item.x === this.player.x &&
        item.y === this.player.y &&
        !this.vectorIds.has(item.id)
    );

    if (!spawn) {
      return null;
    }

    return this.vectorCatalog.find(
      item => item.id === spawn.id
    ) || null;
  }

  // Memeriksa apakah pemain berada di tepi jembatan.
  nearBridge() {
    const { x, y } = this.player;

    return !this.bridgeOpen &&
      x === BRIDGE.x &&
      (
        y === BRIDGE.startY - 1 ||
        y === BRIDGE.endY + 1
      );
  }

  // Persentase konstruksi jembatan antara 0 dan 1.
  bridgeProgress(time = performance.now()) {
    if (!this.bridgeOpen) {
      return 0;
    }

    if (this.bridgeBuiltAt === null) {
      return 1;
    }

    return Math.min(
      1,
      Math.max(
        0,
        (time - this.bridgeBuiltAt) / BRIDGE_BUILD_MS
      )
    );
  }

  bridgeReady() {
    return this.bridgeProgress() >= 1;
  }

  // Move by whole tiles, stopping at the first obstacle. Diagonals need both side tiles clear.
  move(dx, dy) {
    if (!Number.isSafeInteger(dx) || !Number.isSafeInteger(dy)) return false;
    const steps = Math.max(Math.abs(dx), Math.abs(dy));
    const startX = this.player.x;
    const startY = this.player.y;
    for (let step = 1; step <= steps; step++) {
      const x = startX + Math.sign(dx) * Math.round(step * Math.abs(dx) / steps);
      const y = startY + Math.sign(dy) * Math.round(step * Math.abs(dy) / steps);
      const prevX = this.player.x;
      const prevY = this.player.y;
      const bridgeReady = this.bridgeReady();

      if (
        !canEnter(x, y, bridgeReady) ||
        (
          x !== prevX &&
          y !== prevY &&
          (
            !canEnter(x, prevY, bridgeReady) ||
            !canEnter(prevX, y, bridgeReady)
          )
        )
      ) {
        break;
      }
      this.player.x = x;
      this.player.y = y;
    }
    const moved = this.player.x !== startX || this.player.y !== startY;
    stepPenjinak(this.player.actor, dx, dy, moved);
    return moved;
  }

  nearStairs() {
    return Math.abs(this.player.x - STAIRS.x) + Math.abs(this.player.y - STAIRS.y) <= 1;
  }

  nearSignpost() {
    const { x, y } = this.player;
    return Math.abs(SIGNPOST.x - x) + Math.abs(SIGNPOST.y - y) === 1;
  }

  nearby() {
    const { x, y } = this.player;
    const id = encounters.findIndex(npc => Math.abs(npc.x - x) + Math.abs(npc.y - y) === 1);
    return id === -1 ? null : id;
  }

  // Player coordinates use tiles. Camera coordinates are pixels in the map.
  state() {
    const { x, y } = this.player;
    return {
      x, y,
      cameraX: cameraOffset(x, WIDTH / 2, WIDTH, COLUMNS),
      cameraY: cameraOffset(y, 112, HEIGHT, ROWS),
    };
  }

  drawVectorItems(ctx, time) {
    ctx.save();

    for (const spawn of VECTOR_SPAWNS) {
      if (this.vectorIds.has(spawn.id)) {
        continue;
      }

      const item = this.vectorCatalog.find(
        vector => vector.id === spawn.id
      );

      if (!item) {
        continue;
      }

      const x = spawn.x * TILE + 8;
      const y = spawn.y * TILE + 8;

      const bob = Math.round(
        Math.sin(time / 250 + spawn.id) * 2
      );

      // Bayangan.
      rect(ctx, '#111019', x - 5, y + 5, 10, 3);

      // Badan kristal berbentuk pixel art.
      ctx.fillStyle = '#f4c95d';
      ctx.beginPath();

      ctx.moveTo(x, y - 6 + bob);
      ctx.lineTo(x + 5, y + bob);
      ctx.lineTo(x, y + 6 + bob);
      ctx.lineTo(x - 5, y + bob);

      ctx.closePath();
      ctx.fill();

      rect(
        ctx,
        '#fff2b2',
        x - 1,
        y - 4 + bob,
        2,
        3
      );

      // Label vektor A, B, C atau D.
      ctx.fillStyle = '#ffffff';
      ctx.font = 'bold 7px monospace';
      ctx.textAlign = 'center';

      ctx.fillText(
        item.label,
        x,
        y - 8 + bob
      );
    }

    ctx.restore();
  }

  drawBridge(ctx, time) {
    const left = BRIDGE.x * TILE;
    const top = BRIDGE.startY * TILE;
    const bottom = (BRIDGE.endY + 1) * TILE;

    const height = bottom - top;

    const plankHeight = 8;
    const plankCount = height / plankHeight;

    // Tiang pada kedua ujung jembatan.
    for (const y of [top - 3, bottom]) {
      rect(ctx, '#61432e', left, y, 5, 3);
      rect(ctx, '#61432e', left + 11, y, 5, 3);

      rect(ctx, '#d3a66d', left, y, 1, 3);
      rect(ctx, '#d3a66d', left + 11, y, 1, 3);
    }

    const progress = this.bridgeProgress(time);

    if (progress <= 0) {
      return;
    }

    const builtPlanks = Math.floor(
      progress * plankCount
    );

    // Papan terbentuk dari atas ke bawah.
    for (let i = 0; i < builtPlanks; i++) {
      const y = top + i * plankHeight;

      // Dasar papan.
      rect(
        ctx,
        '#62432d',
        left,
        y,
        TILE,
        plankHeight
      );

      // Permukaan papan.
      rect(
        ctx,
        '#bb8951',
        left + 2,
        y,
        TILE - 4,
        plankHeight - 1
      );

      // Highlight kayu.
      rect(
        ctx,
        '#e3bb7e',
        left + 2,
        y,
        1,
        plankHeight - 1
      );

      // Paku papan.
      rect(ctx, '#514039', left + 4, y + 2, 2, 2);
      rect(ctx, '#514039', left + 10, y + 2, 2, 2);
    }
  }

  draw(timeMs = 0) {
    const ctx = this.ctx;
    const { cameraX, cameraY } = this.state();
    const time = Number.isFinite(timeMs) ? Math.max(0, timeMs) : 0;
    ctx.save();
    ctx.translate(-cameraX, -cameraY);
    const right = cameraX + WIDTH;
    const bottom = cameraY + HEIGHT;
    for (let y = Math.floor(cameraY / TILE); y < Math.ceil(bottom / TILE); y++) {
      for (let x = Math.floor(cameraX / TILE); x < Math.ceil(right / TILE); x++) {
        drawGround(ctx, x, y, time);
      }
    }
    this.drawBridge(ctx, time);
    this.drawVectorItems(ctx, time);

    // Sort at the feet so walking north of a tree hides the player behind its crown.
    const visible = scenery.filter(prop => prop.type === 'tower' || (
      prop.x * TILE >= cameraX - 24 && prop.x * TILE < right + 8 &&
      prop.y * TILE >= cameraY - 16 && prop.y * TILE < bottom + 16
    ));
    visible.push({ ...this.player, type: 'player' });
    visible.sort((a, b) => a.y - b.y);
    for (const prop of visible) {
      const x = prop.x * TILE;
      const y = prop.y * TILE;
      switch (prop.type) {
        case 'tree': drawTree(ctx, x, y, (prop.x + prop.y) % 3 === 0); break;
        case 'tower': drawTower(ctx, prop.x, prop.y); break;        
        case 'lantern': drawLantern(ctx, x, y); break;
        case 'signpost': drawSignpost(ctx, x, y, this.sprites['tombstone']); break;
        case 'player': drawPenjinak(ctx, prop.actor, x + TILE / 2, y + TILE - 2, time); break;
        case 'actor': drawActor(ctx, prop, this.sprites[prop.sprite], time); break;
      }
    }
    ctx.restore();
  }
}
