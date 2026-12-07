Had to take a few minutes to draw the problem on paint and understand how I'd do it myself.

I first thought that they didn't give you all the connections, but they do.

I was trying to figure out how to assign them to squares and the idea of probability collapse came to mind.

I took a short break and then noticed that the centre is the only point with the property of being equidistant
from all corners, so I used that to solve part 1.

I thought it was possible to use the distance to 3 known points like a GPS, but that didn't work, so I'll be back to
the collapse solutions later...

So, if you fill two edges of the grid the rest should be collapsible.

- Choose two points A, B known to be corners.
- Check if they are adjacent by calculating the distance between them, it should be the width of the grid.
- Find another corner C. These are the XY coordinate axis.
- To find an edge between them, find all points where dist(P, A) + dist(P, B) == width.
- After two edges are found, the rest should be collapsible, like Minecraft water sources.
