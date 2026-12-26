import { mockIPC, mockWindows } from '@tauri-apps/api/mocks'
import { flushSync, mount, unmount } from 'svelte'
import { afterEach, beforeEach, expect, test, vi } from 'vitest'
import App from './App.svelte'

const FIELDS = { beginner: [9, 9], intermediate: [16, 16], expert: [30, 16] }
type Level = keyof typeof FIELDS

let app: Record<string, unknown>
let commands: string[]

async function resize(width: number, height: number) {
  Object.assign(window, { innerWidth: width, innerHeight: height })
  window.dispatchEvent(new Event('resize'))
  await settle()
}

async function settle() {
  await new Promise((resolve) => setTimeout(resolve, 5))
  flushSync()
}

async function pick(level: Level) {
  const buttons = [...document.querySelectorAll<HTMLElement>('nav button')]
  buttons.find((button) => button.textContent === level)!.click()
  await settle()
}

async function zoom(key: string) {
  window.dispatchEvent(new KeyboardEvent('keydown', { key, metaKey: true }))
  await settle()
}

const size = () => [window.innerWidth, window.innerHeight]
const scale = () => Number(document.querySelector('main')!.getAttribute('style')!.match(/zoom: ([\d.]+)/)![1])
/** The size of a window that is exactly as large as the game. */
const snug = (level: Level, at: number) => {
  const [columns, rows] = FIELDS[level]
  return [Math.ceil((columns * 28 + 24) * at), Math.ceil((rows * 28 + 184) * at)]
}

beforeEach(async () => {
  commands = []
  vi.stubGlobal('screen', { availWidth: 1512, availHeight: 948 })
  Object.assign(window, { innerWidth: 483, innerHeight: 763 })
  mockWindows('main')
  mockIPC((command, args) => {
    commands.push(command)
    if (command === 'plugin:window|set_size') {
      const { width, height } = (args as any).value.size
      void resize(width, height)
      return
    }
    if (command !== 'new_game') return
    const { level } = args as { level: Level }
    const [width, rows] = FIELDS[level]
    // An open 1 in the corner, everything else hidden.
    const cells = '1' + '#'.repeat(width * rows - 1)
    return { level, width, status: 'playing', mines_left: 10, seconds: 0, cells, best: null, record: false }
  })
  app = mount(App, { target: document.body })
  await settle()
})

afterEach(() => unmount(app))

test('a standard window is as large as the field on every level', async () => {
  expect(size()).toEqual(snug('beginner', 1.75))
  await pick('expert')
  expect(size()).toEqual(snug('expert', 908 / 632))
  await pick('beginner')
  expect(size()).toEqual(snug('beginner', 1.75))
})

test('a window dragged to the top edge keeps its size and the game fills it', async () => {
  await resize(1496, 900)
  for (const level of ['expert', 'intermediate'] as const) {
    await pick(level)
    expect(size()).toEqual([1496, 900])
    expect(scale()).toBeCloseTo(900 / 632)
  }
})

test('a window resized by hand keeps its scale on the next level', async () => {
  await resize(300, 480)
  await pick('intermediate')
  expect(size()).toEqual(snug('intermediate', 300 / 276))
})

test('leaving full screen fits the window to a level picked there', async () => {
  await resize(600, 700)
  await resize(1512, 949)
  await pick('expert')
  await resize(600, 700)
  expect(size()).toEqual(snug('expert', 908 / 632))
})

test('leaving full screen fits a level picked while it was still growing', async () => {
  await resize(900, 800)
  await pick('expert')
  await resize(1512, 949)
  await resize(483, 763)
  expect(size()[0] / size()[1]).toBeCloseTo(864 / 632, 2)
})

test('leaving full screen on the same level leaves the window where it was', async () => {
  commands = []
  await resize(1512, 949)
  await resize(483, 763)
  expect(commands).toEqual([])
})

test('zoom resizes a standard window', async () => {
  await zoom('+')
  expect(scale()).toBeCloseTo(1.75 * 1.1, 2)
  expect(size()).toEqual(snug('beginner', 1.75 * 1.1))
  await zoom('0')
  expect(size()).toEqual(snug('beginner', 1.75))
})

test('zoom works inside a window that fills the screen', async () => {
  await resize(1512, 949)
  const fit = scale()
  await zoom('-')
  expect(scale()).toBeCloseTo(fit / 1.1)
  await zoom('0')
  expect(scale()).toBeCloseTo(fit)
  expect(size()).toEqual([1512, 949])
})

test('zooming in at the limit of the screen does not shrink other levels', async () => {
  await pick('expert')
  await zoom('+')
  await pick('beginner')
  expect(size()).toEqual(snug('beginner', 1.75))
})

test('pressing a number sinks the tiles around it until release', () => {
  const cells = [...document.querySelectorAll('.board button')]
  cells[0].dispatchEvent(new PointerEvent('pointerdown', { button: 0, bubbles: true }))
  flushSync()
  const sunk = cells.flatMap((cell, index) => (cell.classList.contains('sunk') ? index : []))
  expect(sunk).toEqual([0, 1, 9, 10])
  window.dispatchEvent(new PointerEvent('pointerup'))
  flushSync()
  expect(document.querySelector('.sunk')).toBeNull()
})
