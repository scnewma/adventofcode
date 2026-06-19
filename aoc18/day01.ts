import { run } from "./lib.ts"

function part01(input: string): number {
  return deltas(input).reduce((sum, delta) => sum + delta, 0)
}

function part02(input: string): number {
  let freq = 0
  const seen = new Set<number>()
  for (const delta of cycle(deltas(input))) {
    freq += delta
    if (seen.has(freq)) {
      return freq
    }
    seen.add(freq)
  }

  throw new Error("solution not found")
}

function deltas(input: string): number[] {
  return input.trim().split("\n").map(Number)
}

function* cycle<T>(items: T[]): IterableIterator<T> {
  while (true) yield* items
}

await run({
  part01, part02,
  want: { part01: 416, part02: 56752 }
})
