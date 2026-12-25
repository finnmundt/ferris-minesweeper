<script lang="ts">
  import { invoke } from '@tauri-apps/api/core'
  import { LogicalSize } from '@tauri-apps/api/dpi'
  import { getCurrentWindow } from '@tauri-apps/api/window'
  import { onMount, tick } from 'svelte'
  import { play } from './sound'
  import { ferris, flag, mine } from './sprites'

  const LEVELS = ['beginner', 'intermediate', 'expert'] as const
  type Level = (typeof LEVELS)[number]

  // Mirrors `Reply` in src-tauri/src/main.rs and `View` in game.rs.
  interface Game {
    level: Level
    width: number
    status: 'ready' | 'playing' | 'won' | 'lost'
    mines_left: number
    seconds: number
    cells: string
    best: number | null
    record: boolean
  }

  const NAMES: Record<string, string> = {
    '#': 'hidden',
    F: 'flag',
    X: 'wrong flag',
    '*': 'mine',
    '!': 'mine you hit',
    '0': 'empty',
  }

  let game = $state.raw<Game>()
  let seconds = $state(0)
  let cursor = $state(0)
  let pressing = $state(false)
  let muted = $state(localStorage.getItem('muted') === 'true')
  let frame: HTMLElement
  let board = $state<HTMLElement>()

  const status = $derived(game?.status)
  const over = $derived(status === 'won' || status === 'lost')
  const mood = $derived(status === 'won' || status === 'lost' ? status : pressing ? 'nervous' : 'calm')
  const message = $derived(
    status === 'lost' ? 'OUCH!' : status === 'won' ? (game?.record ? 'NEW RECORD!' : 'YOU WIN!') : '',
  )

  onMount(() => start('beginner'))

  $effect(() => {
    if (status !== 'playing') return
    const began = performance.now()
    const timer = setInterval(() => {
      seconds = Math.min(999, Math.floor((performance.now() - began) / 1000))
    }, 250)
    return () => clearInterval(timer)
  })

  async function start(level: Level) {
    const resize = level !== game?.level
    game = await invoke<Game>('new_game', { level })
    seconds = 0
    if (!resize) return
    const height = game.cells.length / game.width
    cursor = Math.floor(height / 2) * game.width + Math.floor(game.width / 2)
    await tick()
    const appWindow = getCurrentWindow()
    await appWindow.setSize(new LogicalSize(frame.offsetWidth, frame.offsetHeight))
    await appWindow.center()
  }

  async function act(command: 'dig' | 'flag', cell: number) {
    cursor = cell
    focusCursor()
    const next = await invoke<Game>(command, { cell })
    if (next.cells === game?.cells) return
    game = next
    if (over) seconds = next.seconds
    if (!muted) play(next.status === 'won' || next.status === 'lost' ? next.status : command)
  }

  function focusCursor() {
    ;(board?.children[cursor] as HTMLElement).focus()
  }

  function toggleSound() {
    muted = !muted
    localStorage.setItem('muted', String(muted))
  }

  function onkeydown(event: KeyboardEvent) {
    if (!game || event.metaKey || event.ctrlKey || event.altKey) return
    const key = event.key.toLowerCase()
    if (key === 'n' && !event.repeat) start(game.level)
    if (key === 'f' && !event.repeat) act('flag', cursor)
    if (!key.startsWith('arrow')) return

    event.preventDefault()
    // The first arrow key only shows where the cursor is.
    if (board?.contains(document.activeElement)) {
      const column = cursor % game.width
      if (key === 'arrowleft' && column > 0) cursor--
      if (key === 'arrowright' && column < game.width - 1) cursor++
      if (key === 'arrowup' && cursor >= game.width) cursor -= game.width
      if (key === 'arrowdown' && cursor + game.width < game.cells.length) cursor += game.width
    }
    focusCursor()
  }

  function label(cell: string, index: number, width: number) {
    const name = NAMES[cell] ?? `${cell} mines nearby`
    return `Row ${Math.floor(index / width) + 1}, column ${(index % width) + 1}: ${name}`
  }

  function counter(value: number) {
    return value < 0 ? '-' + String(-value).padStart(2, '0') : String(value).padStart(3, '0')
  }
</script>

<svelte:window
  {onkeydown}
  onpointerup={() => (pressing = false)}
  onpointercancel={() => (pressing = false)}
  oncontextmenu={(event) => {
    event.preventDefault()
    pressing = false
  }}
/>

<main bind:this={frame} style:--flag="url({flag})" style:--mine="url({mine})">
  {#if game}
    <nav aria-label="Level">
      {#each LEVELS as level (level)}
        <button aria-pressed={level === game.level} onclick={() => start(level)}>{level}</button>
      {/each}
    </nav>

    <header>
      <span class="counter" role="img" aria-label="{game.mines_left} mines left">{counter(game.mines_left)}</span>
      <button class="ferris" aria-label="New game" onclick={() => start(game!.level)}>
        <img src={ferris[mood]} alt="" width="78" height="48" draggable="false" />
      </button>
      <span class="counter" role="img" aria-label="{seconds} seconds">{counter(seconds)}</span>
    </header>

    <div class={['board', { over }]} bind:this={board} role="group" aria-label="Minefield" style:--columns={game.width}>
      {#each game.cells as cell, index (index)}
        <button
          data-cell={cell}
          tabindex={index === cursor ? 0 : -1}
          aria-label={label(cell, index, game.width)}
          onpointerdown={(event) => (pressing = event.button === 0 && !event.ctrlKey && !over)}
          onclick={(event) => {
            // Ctrl+click is the right click of a Mac.
            if (!event.ctrlKey) act('dig', index)
          }}
          oncontextmenu={() => act('flag', index)}>{cell > '0' && cell < '9' ? cell : ''}</button
        >
      {/each}
    </div>

    <footer>
      <span>BEST {game.best === null ? '---' : counter(game.best)}</span>
      <strong role="status">{message}</strong>
      <button onclick={toggleSound} aria-pressed={!muted}>SOUND {muted ? 'OFF' : 'ON'}</button>
    </footer>
  {/if}
</main>

<style>
  main {
    display: grid;
    gap: 12px;
    width: max-content;
    padding: 12px;
  }

  nav,
  header,
  footer {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }

  nav {
    justify-content: center;
    gap: 4px;
  }

  nav button,
  footer button {
    padding: 8px 6px;
    color: var(--muted);
    text-transform: uppercase;
  }

  nav button:hover,
  footer button:hover {
    color: var(--text);
  }

  nav button[aria-pressed='true'] {
    background: var(--rust);
    color: var(--night);
  }

  header {
    padding: 8px;
    background: var(--floor);
    box-shadow: inset 0 0 0 4px var(--tile-dark);
  }

  .counter {
    padding: 8px 6px 6px 8px;
    background: #000;
    color: var(--rust);
    font-size: 16px;
  }

  .ferris {
    padding: 6px 8px;
  }

  .ferris:active {
    transform: translateY(2px);
  }

  .ferris img {
    display: block;
  }

  .board {
    display: grid;
    /* 16 rows of 28px still fit a 1080p laptop at 150% scaling. */
    grid-template-columns: repeat(var(--columns), 28px);
    grid-auto-rows: 28px;
    justify-self: center;
  }

  .board button {
    padding: 2px 0 0 2px;
    background: var(--floor) center / 20px no-repeat;
    box-shadow: inset 0 0 0 1px var(--night);
    font-size: 16px;
  }

  .board button:is([data-cell='#'], [data-cell='F'], [data-cell='X']) {
    background-color: var(--tile);
    box-shadow:
      inset -3px -3px var(--tile-dark),
      inset 3px 3px var(--tile-light);
  }

  .board:not(.over) button[data-cell='#']:hover {
    background-color: #5a4e47;
  }

  .board:not(.over) button[data-cell='#']:active {
    background-color: var(--floor);
    box-shadow: inset 0 0 0 1px var(--night);
  }

  .board button:is([data-cell='F'], [data-cell='X']) {
    background-image: var(--flag);
  }

  .board button[data-cell='X'] {
    background-image:
      linear-gradient(45deg, transparent 47%, var(--text) 47% 53%, transparent 53%),
      linear-gradient(-45deg, transparent 47%, var(--text) 47% 53%, transparent 53%), var(--flag);
  }

  .board button:is([data-cell='*'], [data-cell='!']) {
    background-color: var(--tile);
    background-image: var(--mine);
  }

  .board button[data-cell='!'] {
    background-color: #ff3b30;
  }

  [data-cell='1'] { color: #5ad1ff; }
  [data-cell='2'] { color: #7be07b; }
  [data-cell='3'] { color: #ff6f61; }
  [data-cell='4'] { color: #b99bff; }
  [data-cell='5'] { color: #ffb02e; }
  [data-cell='6'] { color: #3fe0c5; }
  [data-cell='7'] { color: #ffffff; }
  [data-cell='8'] { color: #b8aea8; }

  footer {
    color: var(--muted);
  }

  footer button {
    margin-right: -6px;
  }

  footer strong {
    color: var(--rust);
    font-weight: normal;
  }
</style>
