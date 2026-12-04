# Notes

we are trying to figure out the minimum amount of instructions to print the barcodes

if there is only one color or 0, then the instruction is 1.

we should do a basic pattern match algorithm.

We list all possible patterns and count which one is the simplest to repeat.

The most amount of instructions is the length of line.


Okay, so we got two cases: either there is a pattern and thereby we can repeat or the number of instructions is equal to the lines.

If there is a pattern, then it will work from the beginning.

If there is a pattern, its length >=2, so the line length must have certain prime factors or be equal to 1. 


?r??b -> 5
?r??b -> 5

b

? ? ? ? b -> 1

pattern_length * number of applications

true 