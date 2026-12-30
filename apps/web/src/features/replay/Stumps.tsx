import type { Report } from '../../lib/types.ts';
import styles from './Stumps.module.css';

/** Metres that are shown around the wicket. */
const SIDE = 0.3;
const OVER = 0.3;

/**
 * The wicket from the front. Each dot is one way that fits the film. Together they show how sure
 * the answer is.
 */
export function Stumps({ report }: { report: Report }) {
  const { width, height } = report.batter;
  const top = height + OVER;
  const across = width / 2 + SIDE;
  const stumps = width < 0.26 && height > 0.5;
  const inside = ({ end: [x, z] }: Report['tries'][number]) =>
    Math.abs(x) < width / 2 + report.ballRadius && z < height + report.ballRadius;
  const hits = report.tries.filter(inside).length;
  const share = Math.round((100 * hits) / Math.max(1, report.tries.length));
  const { x, z } = report.end;
  return (
    <figure className={styles.stumps}>
      <svg
        viewBox={`${-across} ${-top} ${2 * across} ${top + 0.06}`}
        role="img"
        aria-label={`The wicket from the front. ${share}% of all ways that fit the film hit it.`}
      >
        <line x1={-across} x2={across} y1={0} y2={0} className={styles.ground} />
        {stumps ? (
          <>
            {[-1, 0, 1].map((side) => (
              <rect
                key={side}
                x={side * (width / 2 - 0.019) - 0.019}
                y={-height}
                width={0.038}
                height={height}
                className={styles.wood}
              />
            ))}
            <rect x={-width / 2} y={-height - 0.012} width={width} height={0.014} />
          </>
        ) : (
          <rect x={-width / 2} y={-height} width={width} height={height} className={styles.wood} />
        )}
        {report.tries.slice(0, 220).map((one, i) => (
          <circle
            // The ways have no names, and never change their order.
            key={i}
            cx={one.end[0]}
            cy={-one.end[1]}
            r={0.0075}
            className={inside(one) ? styles.hit : styles.miss}
          />
        ))}
        <circle cx={x} cy={-z} r={report.ballRadius} className={styles.ball} />
      </svg>
      <figcaption>
        <strong>{share}%</strong> of all ways that fit the film hit the wicket
      </figcaption>
    </figure>
  );
}
