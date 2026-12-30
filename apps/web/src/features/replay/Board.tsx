import type { Judged, Said } from '../../lib/types.ts';
import { ANSWERS, reasonOf, rowsOf } from '../../lib/words.ts';
import styles from './Board.module.css';
import { Stumps } from './Stumps.tsx';

/** The answer, as the board of a stadium shows it. */
export function Board({ judged, said }: { judged: Judged; said: Said }) {
  const { report, verdict } = judged;
  const drawn = verdict.answer !== 'notSeen' && !report.passed;
  return (
    <section className={styles.board} aria-label="The decision">
      <div className={styles.says}>
        <ul className={styles.rows}>
          {rowsOf(judged, said).map(({ name, says, lamp }) => (
            <li key={name} data-lamp={lamp}>
              <span>{name}</span>
              <strong>{says}</strong>
            </li>
          ))}
        </ul>
        <p className={styles.answer} data-answer={verdict.answer} role="status">
          {ANSWERS[verdict.answer]}
        </p>
        <p className={styles.reason}>{reasonOf(judged, said)}</p>
        <dl className={styles.numbers}>
          <div>
            <dt>From the hand</dt>
            <dd>{Math.round(report.speed)} km/h</dd>
          </div>
          <div>
            <dt>Ball seen in</dt>
            <dd>{report.spots.length} pictures</dd>
          </div>
        </dl>
      </div>
      {drawn && <Stumps report={report} />}
    </section>
  );
}
