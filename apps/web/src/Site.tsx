import { MyStreet } from './features/match/MyStreet.tsx';
import { UmpireGame } from './features/umpire/UmpireGame.tsx';
import styles from './Site.module.css';

const CODE = 'https://github.com/zohad1/street-cricket-drs';

export function Site() {
  return (
    <>
      <header className={styles.top}>
        <p className={styles.name}>Street Cricket DRS</p>
        <nav aria-label="Main">
          <a href="#street">Your street</a>
          <a href="#limits">What it cannot do</a>
          <a href={CODE}>Code</a>
        </nav>
      </header>
      <main>
        <section className={styles.first}>
          <div className={styles.words}>
            <h1>Out or not out? Ask the phone behind the bowler.</h1>
            <p>
              One phone films the ball, works out where it would have gone, and says how sure it is.
              If it is too close, it says so. Try to be the umpire first.
            </p>
            <a className="button strong" href="#street">
              Use it in your street
            </a>
          </div>
          <UmpireGame />
        </section>
        <section id="street" className={styles.street}>
          <h2>In your own street</h2>
          <p>
            Put the phone on a wall, a chair or a stand, chest high, and do not touch it again. Say
            what your wickets are. Then shout.
          </p>
          <MyStreet />
        </section>
        <section id="limits" className={styles.limits}>
          <h2>What it cannot do</h2>
          <ul>
            <li>
              It cannot see whether the ball touched the bat, or whether the batter tried to play.
              You tell it.
            </li>
            <li>
              It needs to see the ball after it pitched. If a leg or a bowler hides it, the answer
              is “not seen”.
            </li>
            <li>
              A white ball in front of white pads is hard. In our tests it gave no answer for almost
              half of those balls.
            </li>
            <li>
              It was tested on balls drawn by a computer, where the truth is known. About 4 of 100
              sure answers were wrong, all of them at the edge of the wicket. It has not been tested
              in a real match yet.
            </li>
          </ul>
        </section>
      </main>
      <footer className={styles.end}>
        <p>
          Free, without an account, and it works without sending pictures anywhere.{' '}
          <a href={`${CODE}/blob/main/docs/how-it-works.md`}>How it works</a>
        </p>
      </footer>
    </>
  );
}
