# 3. Find the ball without a trained model

## The question

The ball is between 4 and 20 pixels wide, smeared, and has the colour of tape. How is it found?

## Compared

| Way | For | Against |
| --- | --- | --- |
| A trained detector | Knows how a ball looks | Needs thousands of marked films of taped balls in streets, which nobody has. Too slow for 60 pictures a second on a cheap phone |
| Only what changed since the last pictures | Quick, needs no examples | Loses the ball in front of people, because there everything changes |
| Only bright dots | Finds the ball in front of people | Finds windows, leaves and shoes as well |
| Both, up to 40 spots in each picture, and then physics decides | Quick, and it does not matter that most spots are wrong | The search has to be good |

## Decided

Both, and physics decides.

What was learned on the way:

- At first the first 40 spots were kept, from top to bottom. The ball was often number 41. Now the 40 clearest are kept.
- A crowd of spots supports any way through it. So a spot counts more if there are few others around it.
- Pictures from after the batter pulled the whole flight away. Now the way ends where the batter is met.
- A bowling arm also flies in a curve. So a way needs a certain score, or the answer is "I did not find the ball".
