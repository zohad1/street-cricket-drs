import styles from './Sketch.module.css';

/** Where the phone has to stand, from above. */
export function Sketch() {
  return (
    <svg
      viewBox="0 0 640 150"
      className={styles.sketch}
      role="img"
      aria-label="From above: the phone stands 3 to 5 metres behind the bowler's wicket, in the middle, and looks along the pitch to the batter."
    >
      <path d="M70 75 L600 18 V132 Z" className={styles.sight} />
      <rect x="200" y="54" width="350" height="42" className={styles.pitch} />
      <g className={styles.wicket}>
        <rect x="196" y="62" width="7" height="26" />
        <rect x="547" y="62" width="7" height="26" />
      </g>
      <rect x="54" y="62" width="14" height="26" rx="3" className={styles.phone} />
      <circle cx="222" cy="43" r="9" className={styles.person} />
      <circle cx="528" cy="66" r="9" className={styles.person} />
      <path d="M70 118 H196" className={styles.measure} />
      <text x="133" y="140">
        3 to 5 m
      </text>
      <text x="61" y="50">
        Phone
      </text>
      <text x="222" y="26">
        Bowler
      </text>
      <text x="528" y="48">
        Batter
      </text>
    </svg>
  );
}
