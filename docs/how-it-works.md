# How it works

## 1. Where the phone is

You mark four corners of each wicket. Their real sizes and the length of the pitch are known, so there is only one place from which a camera sees them like that. The program finds this place, the direction, and the zoom. It draws the pitch into your picture, so you see at once if something is wrong.

A corner that is 2 pixels off is 5 cm at the far wicket. So each end is shown large when you mark it.

## 2. What could be the ball

The program learns how the empty street looks, and forgets it slowly, because the sun moves. In each new picture it takes up to 40 small spots that

- were not there before, or are brighter than what is left, right, above and below them, and
- have about the colour of the ball.

Most of them are fingers, shoes, and leaves.

## 3. Which spots are the ball

A bowled ball obeys physics: it falls, the air slows it, it bounces once. The program looks for the row of spots that fits such a flight from a hand near the bowler's wicket. Shoes do not fly like that. If no row fits well, it says that it did not find the ball, and you can mark it by hand.

## 4. How deep it is

One camera sees a direction, not a distance. Three things say how far away the ball is:

- **Gravity.** It is the same everywhere. A ball that falls quickly in the picture is near.
- **The bounce.** At that moment the ball is on the ground, and the ground is known.
- **Its size** in the picture, which helps a little.

## 5. Where it would have gone

The place of the phone and the flight are found together, so that a small mistake in your marks may be corrected by the ball. Then the program tries 400 other places and flights that fit the film about as well, and follows each of them to the wicket. These are the dots in front of the stumps.

## 6. What the law says

For each of the 400 ways it goes through Law 36: did it pitch outside leg, where did it meet the batter, would it have hit? If at least 85% of them are out, the answer is "out". If at most 15% are, it is "not out". Between them it is "too close", and the umpire decides.

A ball hits if any part of it touches the wicket. In line means that its middle is between the outer edges of the stumps.

## What it cannot do

- **It has never seen a real match.** All numbers come from films that a computer drew, with grain, smear, shadows, wind and passers-by. Real films will be worse, and nobody knows yet by how much.
- **It is wrong sometimes, even when it is sure.** In the made-up films in about 4 of 100 sure answers. Of 200 balls at 30 pictures a second, the five wrong ones all went past the very edge or the top of the wicket.
- **It does not see the bat.** Whether the ball touched the bat first, and whether the batter tried to play, only people can say. It does not hear an edge.
- **It does not see a no-ball.**
- **White ball, white pads:** in almost half of the films it lost the ball after the bounce and said so. Red or yellow tape is much better.
- **It needs the ball after the bounce,** in at least 2 pictures. A bowler who runs in front of the phone hides it. So do full balls at the feet with only 30 pictures a second.
- **The ground must be flat,** and the ball may bounce only once before the batter. A stone that it hits is only noticed if the ball was seen after it.
- **The phone must not move** after you marked the wickets. The program notices it, but you have to mark them again.
- **A slow phone leaves out pictures.** On a laptop, looking at one picture of 1280 × 720 takes about 5 ms and a decision less than half a second. On phones it was not measured. If a film is played and pictures were left out, the program plays it again, as slowly as it needs. With a processor made 15 times slower it still found the right answer in the sample film, after 17 seconds.

## Tips

- Put the phone 3 to 5 m behind the bowler's wicket, in the middle, or up to 60 cm to the side where the bowler does not run.
- Chest high: 1.2 to 1.6 m.
- Measure the pitch with a tape once. Paces are worse, and the program then says "too close" more often.
- Use a ball in a colour that nobody wears.
- For the best result, film in slow motion with the phone's camera and open the film here.
