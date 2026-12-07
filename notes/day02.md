# Part 1

Reading the input I was for sure expecting it to be something turing-machine related, but it was simpler than what I
expected.

I'm not sure if the modular arithmetic I conjured up can be simplified, but it works. I feel like these are always trial
and error to get right.

# Part 2

I was scared that this would be much more complicated, but if you think about it you notice that the best waypoint to
go to, apart from the first one where you continue on reds, is the one immediately behind you.

So you just need to sort it, and it actually ends up being faster than part 1 because you fall more often in the if
condition of the distance function.

I considered trying to optimise it by doing some clever lookup based on current index in the pattern + next waypoint,
but I'm sure that in a modern CPU is probably faster to just sum up some integers.
