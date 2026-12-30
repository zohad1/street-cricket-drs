# Street Cricket DRS

[![CI](https://github.com/zohad1/street-cricket-drs/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/zohad1/street-cricket-drs/actions/workflows/ci.yml)

**Try it: [street-cricket-drs.vercel.app](https://street-cricket-drs.vercel.app)**

**Out or not out? Ask the phone behind the bowler.** One phone films the ball, works out where it would have gone after the pad, and says out, not out, or "too close". For streets, roofs and school yards, where nobody has eight cameras.

![The website: the way of the ball in the film, and the decision below it](docs/images/game.webp)

- **One phone, where the umpire stands.** 3 to 5 metres behind the bowler's wicket. No second camera, no stand from a shop.
- **Any wicket.** Three stumps, a plastic chair, a crate, or a brick at the bowler's end. You say how large it is.
- **Says how sure it is.** It tries 400 ways that fit the film about as well. If they do not agree, the answer is "too close", and if the ball was not seen after it pitched, "not seen".
- **Knows Law 36.** Pitched outside leg, met outside off with and without a shot, left-handed batters, full tosses.
- **Notices a moved phone.** Two pixels are enough, because that is 5 cm at the other wicket.
- **Nothing leaves the phone.** There is no server. The page has nowhere to send a picture.
- **Be the umpire first.** The website bowls at you in a made-up street, where the truth is known, and counts who is right more often: you or the phone.

![Marking both wickets on a phone, and a decision](docs/images/street.webp)

## How good it is

Measured with **made-up films**, 60 balls for each row, where the way of the ball is known. The corners were marked wrong by about 1.5 pixels and the length by about 2%, as people do it. "Sure" are the answers without "too close" and "not seen".

| Film | Ball found | Side, usually | Height, usually | Sure | Sure, but wrong |
| --- | --- | --- | --- | --- | --- |
| 30 pictures a second | 100% | 2.7 cm | 3.2 cm | 77% | 4.3% |
| 60 pictures a second | 100% | 1.8 cm | 3.1 cm | 82% | 6.1% |
| 120 pictures a second | 98% | 2.7 cm | 3.3 cm | 85% | 4.0% |
| Smaller picture, 1280 wide | 100% | 2.8 cm | 3.9 cm | 70% | 4.8% |
| Evening, much grain | 100% | 2.0 cm | 3.8 cm | 83% | 4.0% |
| Wind at the phone | 100% | 3.0 cm | 4.8 cm | 83% | 2.0% |
| Green tennis ball | 100% | 2.4 cm | 5.1 cm | 77% | 4.3% |
| White pads and white ball | 97% | 4.1 cm | 4.9 cm | 40% | 0% |
| Corners marked badly | 100% | 4.3 cm | 5.8 cm | 80% | 8.3% |

**It has not been used in a real match yet.** Real streets have worse light, worse cameras and people who stand in the way. [How it works](docs/how-it-works.md) says what it cannot do.

## Run it

You need Node 24. For the engine also Rust with `rustup target add wasm32-unknown-unknown`.

```bash
npm install
npm run dev
```

| Command | What it does |
| --- | --- |
| `npm test` | Tests of the engine: the law, the flight, the camera, the search, and whole films |
| `npm run test:e2e` | The website in Chrome, on a computer and a phone. Build it first |
| `npm run build:engine` | The engine as WebAssembly. The result is in the repository, because the host has no Rust |
| `npm run measure -- 60` | The table above. It draws every picture, so it needs an hour or more |

A camera opens only on `localhost` or with `https`.

## Deploy

One project on Vercel in the free plan, with `vercel.json` as it is. It has only files: no server, no keys, no database.

## More

- [How it works, and what it cannot do](docs/how-it-works.md)
- [Architecture](docs/architecture.md)
- [Design](docs/design.md)
- Decisions: [where the phone stands](docs/adr/0001-the-phone-stands-where-the-umpire-stands.md), [physics instead of a second camera](docs/adr/0002-physics-instead-of-a-second-camera.md), [finding the ball without a trained model](docs/adr/0003-find-the-ball-without-a-trained-model.md), [four answers](docs/adr/0004-four-answers-instead-of-two.md), [the engine in the page](docs/adr/0005-the-engine-works-in-the-page.md)

MIT licence.
