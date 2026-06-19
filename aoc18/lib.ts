export interface Solve {
  part01: (input: string) => number
  part02: (input: string) => number

  want?: {
    part01?: number
    part02?: number
  }
}

export async function run(solve: Solve) {
  const input = await Bun.stdin.text()
  const p1 = solve.part01(input)
  const p2 = solve.part02(input)

  if (solve.want?.part01) {
    console.assert(p1 === solve.want.part01, `part01 incorrect: want ${solve.want.part01}, got ${p1}`)
  }
  if (solve.want?.part02) {
    console.assert(p2 === solve.want.part02, "part02 incorrect: want ${solve.want.part02}, got ${p2}")
  }

  console.log(`Part 1: ${p1}`)
  console.log(`Part 2: ${p2}`)
}
