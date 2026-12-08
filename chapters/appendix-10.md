# Appendix 10 · Computer Graphics

## Why and when

Use homogeneous coordinates when a linear matrix expression must carry a translation. A 2D point uses w=1; a direction uses w=0 and therefore does not translate. With column vectors, the matrix on the right acts first. Test an asymmetric point instead of only the origin when checking composition; rotations and translations generally do not commute.

## Worked check

**Question.** Rotate (1,0) counterclockwise by 90°, then translate by (2,0). What if the order is reversed?

**Answer.** The first order gives (0,1)+(2,0)=(2,1). Translating first gives (3,0), which rotates to (0,3). Write the matrix product as TR for the first order with column vectors.
