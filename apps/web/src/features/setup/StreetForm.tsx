import { BALLS, MEASURED, type Place, THINGS, type Thing } from './place.ts';
import styles from './StreetForm.module.css';

interface Props {
  place: Place;
  onChange: (place: Place) => void;
}

/** What the phone cannot see: how large things are, and how long the pitch is. */
export function StreetForm({ place, onChange }: Props) {
  return (
    <div className={styles.form}>
      <WicketField
        label="Bowler's end"
        value={place.bowler}
        onChange={(bowler) => onChange({ ...place, bowler })}
      />
      <WicketField
        label="Batter's end"
        value={place.batter}
        onChange={(batter) => onChange({ ...place, batter })}
      />
      <fieldset>
        <legend>From wicket to wicket</legend>
        <div className={styles.line}>
          <label>
            <span className="hidden">Metres from wicket to wicket</span>
            <input
              type="number"
              inputMode="decimal"
              min={6}
              max={25}
              step={0.1}
              value={place.length}
              onChange={(event) => onChange({ ...place, length: Number(event.target.value) })}
            />{' '}
            m
          </label>
          <label>
            <span className="hidden">How it was measured</span>
            <select
              value={place.measured}
              onChange={(event) =>
                onChange({ ...place, measured: event.target.value as Place['measured'] })
              }
            >
              {Object.entries(MEASURED).map(([key, { name }]) => (
                <option key={key} value={key}>
                  {name}
                </option>
              ))}
            </select>
          </label>
        </div>
        <p className="quiet">One large step is about 0.8 m. A full pitch has 20.1 m.</p>
      </fieldset>
      <fieldset>
        <legend>The ball</legend>
        <div className={styles.balls}>
          {BALLS.map(({ name, colour }, i) => (
            <label key={name}>
              <input
                type="radio"
                name="ball"
                checked={place.ball === i}
                onChange={() => onChange({ ...place, ball: i })}
              />
              <i style={{ background: colour }} />
              {name}
            </label>
          ))}
        </div>
      </fieldset>
    </div>
  );
}

function WicketField({
  label,
  value,
  onChange,
}: {
  label: string;
  value: Place['bowler'];
  onChange: (value: Place['bowler']) => void;
}) {
  const choose = (thing: Thing) => {
    const { width, height } = THINGS[thing];
    onChange({ thing, width, height });
  };
  const size = (name: 'width' | 'height', words: string) => (
    <label>
      {words}{' '}
      <input
        type="number"
        inputMode="decimal"
        min={5}
        max={200}
        step={1}
        value={Math.round(value[name] * 100)}
        onChange={(event) => onChange({ ...value, [name]: Number(event.target.value) / 100 })}
      />{' '}
      cm
    </label>
  );
  return (
    <fieldset>
      <legend>{label}</legend>
      <select
        aria-label={`What stands at the ${label.toLowerCase()}`}
        value={value.thing}
        onChange={(event) => choose(event.target.value as Thing)}
      >
        {Object.entries(THINGS).map(([key, { name }]) => (
          <option key={key} value={key}>
            {name}
          </option>
        ))}
      </select>
      {value.thing !== 'stumps' && (
        <div className={styles.line}>
          {size('width', 'Wide')}
          {size('height', 'High')}
        </div>
      )}
    </fieldset>
  );
}
