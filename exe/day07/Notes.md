AST reduction



A is x1,y1 from B
B is x2,y2 from C

reduces

A is x1+x2,y1+y2 from C

BETWEEN REDUCTION

A is between B and C 
B is between D (x1,y1) and E (x2,y2)
C is between F (x3,y3) and G (x4,y4)

B = (x1+x2/2, y1+y2/2)
C = (x3+x4/2, y3+y4/2)

A = x1+x2+x3+x4/4, y1+y2+y3+y4/4


A is x1,y1 from B
B is between C (x2,y2) and D (x3,y3)

A = (x2+x3/2 + x1, y2+y3/2 + y1)