// Pixel art as text: one character per pixel, `.` is transparent.
const COLORS: Record<string, string> = {
  o: '#f7642a', // shell
  d: '#a8330f', // shell in shadow
  l: '#ffa066', // shell in light
  k: '#14110f',
  w: '#ffffff',
  g: '#9c938d',
  b: '#5ad1ff',
  r: '#ff3b30',
}

export type Mood = 'calm' | 'nervous' | 'won' | 'lost'

// Ferris is symmetric apart from the face, so only the left half is drawn.
const BODY = [
  '............o',
  '.oo.....o..oo',
  'oo..o..oo.ooo',
  'oo.oo..oooooo',
  'ooooo.ooollll',
  '.ooo..oooooll',
  '..oo.oooooooo',
  '..ooooooooooo',
  '...oooooooooo',
  '.....oooooooo',
  '..ooooooooooo',
  '.oo.ooooooooo',
  'oo.oooddooooo',
  'o..oo..dddddd',
  '...o..oo.....',
  '......o......',
]

// The face replaces 14 pixels from column 6, starting in row 6.
const FACES: Record<Mood, string[]> = {
  calm: [
    'ookkwooookkwoo',
    'ookkkooookkkoo',
    'ookkkooookkkoo',
    'oooooooooooooo',
    'ooookooookoooo',
    'oooookkkkooooo',
  ],
  nervous: [
    'owwwwoooowwwwo',
    'owkkwoooowkkwo',
    'owwwwoooowwwwo',
    'oooooooooooooo',
    'ooooookkoooooo',
    'ooooookkoooooo',
  ],
  won: [
    'kkkkkkkkkkkkkk',
    'okbkkkookbkkko',
    'ookkkooookkkoo',
    'oooooooooooooo',
    'ooookwwwwkoooo',
    'oooookkkkooooo',
  ],
  lost: [
    'ookokooookokoo',
    'oookooooookooo',
    'ookokooookokoo',
    'oooooooooooooo',
    'oooookkkkooooo',
    'ooookooookoooo',
  ],
}

const FLAG = [
  '...wrr....',
  '...wrrrr..',
  '...wrrrrrr',
  '...wrrrrrr',
  '...wrrrr..',
  '...wrr....',
  '...w......',
  '...w......',
  '..ggg.....',
  '.ggggg....',
]

const MINE = [
  '.......wr.',
  '......g..r',
  '....kkg...',
  '..kkkkkk..',
  '.kwwkkkkk.',
  '.kwkkkkkk.',
  '.kkkkkkkk.',
  '.kkkkkkkk.',
  '..kkkkkk..',
  '....kk....',
]

/** Merges each run of equal pixels in a row into one rectangle. */
function paths(rows: string[]): string {
  const shapes: Record<string, string> = {}
  rows.forEach((row, y) => {
    for (const run of row.matchAll(/([^.])\1*/g)) {
      const width = run[0].length
      shapes[run[1]] = (shapes[run[1]] ?? '') + `M${run.index} ${y}h${width}v1h-${width}z`
    }
  })
  return Object.entries(shapes)
    .map(([color, d]) => `<path fill="${COLORS[color]}" d="${d}"/>`)
    .join('')
}

function image(rows: string[]): string {
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${rows[0].length} ${rows.length}" shape-rendering="crispEdges">${paths(rows)}</svg>`
  return `data:image/svg+xml,${encodeURIComponent(svg)}`
}

function drawFerris(mood: Mood): string {
  const rows = BODY.map((half, y) => {
    const row = half + [...half].reverse().join('')
    const face = FACES[mood][y - 6]
    return face ? row.slice(0, 6) + face + row.slice(20) : row
  })
  return image(rows)
}

export const ferris: Record<Mood, string> = {
  calm: drawFerris('calm'),
  nervous: drawFerris('nervous'),
  won: drawFerris('won'),
  lost: drawFerris('lost'),
}
export const flag = image(FLAG)
export const mine = image(MINE)
