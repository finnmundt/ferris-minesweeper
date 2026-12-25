// Each sound is a row of notes: [frequency in Hz, length in seconds].
const SOUNDS = {
  dig: [[330, 0.04], [440, 0.04]],
  flag: [[880, 0.05]],
  won: [[523, 0.09], [659, 0.09], [784, 0.09], [1047, 0.22]],
  lost: [[220, 0.12], [165, 0.12], [110, 0.3]],
}

let audio: AudioContext | undefined
let playing = 0

export async function play(name: keyof typeof SOUNDS) {
  try {
    audio ??= new AudioContext()
    // Counted before the wait, so a sound that ends meanwhile doesn't pause this one.
    playing++
    await audio.resume()
    const volume = new GainNode(audio, { gain: 0.05 })
    const tone = new OscillatorNode(audio, { type: 'square' })
    let time = audio.currentTime
    for (const [frequency, length] of SOUNDS[name]) {
      tone.frequency.setValueAtTime(frequency, time)
      time += length
    }
    tone.connect(volume).connect(audio.destination)
    // A running audio context keeps the sound hardware awake, so pause it when idle.
    tone.onended = () => --playing || audio?.suspend()
    tone.start()
    tone.stop(time)
  } catch {
    // No audio device: the game goes on without sound.
  }
}
