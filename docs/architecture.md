# Architecture

```mermaid
flowchart LR
  camera[Camera or film] --> page
  subgraph browser [The browser]
    page[Page: marks, replay, board] <--> worker
    subgraph worker [Worker]
      canvas[Cuts out the pitch] --> wasm[Engine, WebAssembly]
    end
  end
```

There is no server.

| Folder | What is in it |
| --- | --- |
| `crates/drs` | The engine. It gets pictures and marks, and gives a decision. It knows nothing about the web |
| `crates/street` | A made-up street that draws films in which every ball is known. For tests, for the numbers, and for the game |
| `crates/web` | Both as WebAssembly: questions and answers in JSON, pictures as raw pixels |
| `apps/web` | The website |
| `tools/sample.ts` | Makes the sample film |

## The engine

| File | What it does |
| --- | --- |
| `camera.rs` | From the marked corners to the place of the phone |
| `watch.rs`, `dots.rs` | From pictures to spots |
| `steady.rs` | Notices that the phone was moved, from sharp edges of the street |
| `flight.rs` | Moves a ball: gravity, air, swing, bounce, turn |
| `search.rs` | Finds the spots that fly like a ball |
| `fit.rs` | Moves the place of the phone and the ball until both fit the spots |
| `verdict.rs` | The 400 ways, and Law 36 |
| `math.rs` | Vectors, least squares, and dice that always fall in the same way |

It uses no libraries except `serde` for the shapes of its answers. The same film always gives the same answer.

## The website

| Folder | What is in it |
| --- | --- |
| `lib` | The worker, the shapes of the answers, and the words for them |
| `features/umpire` | The game |
| `features/setup` | Sizes, and the marks |
| `features/match` | The live camera, a film, marks by hand, the result |
| `features/replay` | The film with the way of the ball, the board, the wicket from the front |

A picture goes to the worker without being copied. The worker cuts out the part in which a ball can fly, which is a small part of it, and only this part is looked at. For the replay, it keeps the last 6 seconds. If the phone is too slow, pictures are left out and nothing piles up.

## Tests

- **The law** with given ways, one condition after another, for both hands.
- **The flight** against the school book, forwards and backwards.
- **The camera** with marks from a known place, also with a chair and a brick.
- **The search** among false spots, and with false spots only.
- **Whole films** of the made-up street.
- **The website** in Chrome: the game, the sample film, a camera that plays the sample film, a phone that is moved by 5 pixels, marks by hand, and axe for people who use a screen reader.
