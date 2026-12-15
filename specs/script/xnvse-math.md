---
topic: xnvse-math
system: script
status: draft
---

# xNVSE script functions: arithmetic, random numbers, vectors and quaternions

## Scope

The numeric helper functions of the script extender: rounding, powers and logarithms, the floating remainder, a random number, and the functions on three-component vectors and on quaternions in their old and new forms. Operators of the expression language are in xnvse-expressions; bit functions are in xnvse-bits.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, Ceil | https://geckwiki.com/index.php?title=Ceil | 2026-11-21 |
| GECK Wiki, Floor | https://geckwiki.com/index.php?title=Floor | 2026-11-21 |
| GECK Wiki, Exp | https://geckwiki.com/index.php?title=Exp | 2026-11-21 |
| GECK Wiki, Log10 | https://geckwiki.com/index.php?title=Log10 | 2026-11-21 |
| GECK Wiki, Pow | https://geckwiki.com/index.php?title=Pow | 2026-11-21 |
| GECK Wiki, Fmod | https://geckwiki.com/index.php?title=Fmod | 2026-11-21 |
| GECK Wiki, Rand | https://geckwiki.com/index.php?title=Rand | 2026-11-21 |
| GECK Wiki, V3Length | https://geckwiki.com/index.php?title=V3Length | 2026-11-21 |
| GECK Wiki, V3Normalize | https://geckwiki.com/index.php?title=V3Normalize | 2026-11-21 |
| GECK Wiki, V3NormalizeEx | https://geckwiki.com/index.php?title=V3NormalizeEx | 2026-11-21 |
| GECK Wiki, QNormalize | https://geckwiki.com/index.php?title=QNormalize | 2026-11-21 |
| GECK Wiki, V3Crossproduct | https://geckwiki.com/index.php?title=V3Crossproduct | 2026-11-21 |
| GECK Wiki, V3CrossproductEx | https://geckwiki.com/index.php?title=V3CrossproductEx | 2026-11-21 |
| GECK Wiki, QFromAxisAngle | https://geckwiki.com/index.php?title=QFromAxisAngle | 2026-11-21 |
| GECK Wiki, QFromAxisAngleEx | https://geckwiki.com/index.php?title=QFromAxisAngleEx | 2026-11-21 |
| GECK Wiki, QFromEuler | https://geckwiki.com/index.php?title=QFromEuler | 2026-11-21 |
| GECK Wiki, QFromEulerEx | https://geckwiki.com/index.php?title=QFromEulerEx | 2026-11-21 |
| GECK Wiki, QToEuler | https://geckwiki.com/index.php?title=QToEuler | 2026-11-21 |
| GECK Wiki, QToEulerEx | https://geckwiki.com/index.php?title=QToEulerEx | 2026-11-21 |
| GECK Wiki, QNormalizeEx | https://geckwiki.com/index.php?title=QNormalizeEx | 2026-11-21 |
| GECK Wiki, QMultQuatQuat | https://geckwiki.com/index.php?title=QMultQuatQuat | 2026-11-21 |
| GECK Wiki, QMultQuatQuatEx | https://geckwiki.com/index.php?title=QMultQuatQuatEx | 2026-11-21 |
| GECK Wiki, QMultQuatVector3 | https://geckwiki.com/index.php?title=QMultQuatVector3 | 2026-11-21 |
| GECK Wiki, QMultQuatVector3Ex | https://geckwiki.com/index.php?title=QMultQuatVector3Ex | 2026-11-21 |
| GECK Wiki, QInterpolate | https://geckwiki.com/index.php?title=QInterpolate | 2026-11-21 |
| GECK Wiki, QInterpolateEx | https://geckwiki.com/index.php?title=QInterpolateEx | 2026-11-21 |

## Claims

**Rounding, powers and logarithms**

### C1

- claim: `Ceil` takes one float and returns a float: the smallest whole number that is not below the argument, so 0.1 gives 1, 1.6 gives 2, 3.5 gives 4 and 2.0 stays 2. It is not called on a reference. The page credits it to the Fallout 3 script extender, whose functions the New Vegas extender carries.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ceil
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `Ceil 2.0` returns 3, or `Ceil 0.1` returns 0.

### C2

- claim: `Floor`, short form `flr`, takes one float and returns a float: the largest whole number that is not above the argument. It is not called on a reference and comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=Floor
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `Floor 1.6` returns 2, or the name `flr` does not compile.

### C3

- claim: The page of `Floor` does not show a negative argument, so whether -0.5 gives -1 (true floor) or 0 (cut toward zero) is not documented.
- tag: documented
- source: https://geckwiki.com/index.php?title=Floor
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A reference page or an observation states the result for a negative argument.

### C4

- claim: `Exp` takes one float and returns a float: the exponential of the argument, that is e raised to that power. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=Exp
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `Exp 1` returns a value that is not about 2.71828.

### C5

- claim: `Log10` takes one float and returns a float: the logarithm to base 10 of the argument. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=Log10
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `Log10 1000` returns a value that is not 3.

### C6

- claim: `Pow` takes num1 (float) and num2 (float) and returns a float: num1 raised to the power num2. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=Pow
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `Pow 2 10` returns a value that is not 1024.

### C7

- claim: `Fmod` takes three floats, x, n and offset, in that order, and returns a float: a remainder of x by n computed in floating point, where the `%` operator works on whole numbers. It comes from the Fallout 3 script extender. The page does not mark any of the three as optional and does not say what offset does.
- tag: documented
- source: https://geckwiki.com/index.php?title=Fmod
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `Fmod 7.5 2 0` returns a value that is not 1.5.

### C8

- claim: `Rand` takes Minimum (float) and Maximum (float) and returns a random float between the two. It was added by the New Vegas extender and is not called on a reference. The result is not whole: a script that wants a whole number rounds it down itself or stores it in an integer variable.
- tag: documented
- source: https://geckwiki.com/index.php?title=Rand
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Repeated calls with 0 and 10 return only whole numbers, or return a value outside 0 to 10.

**Vectors**

### C9

- claim: `V3Length`, short form `V3Len`, takes Vector_X, Vector_Y and Vector_Z (floats) and returns a float: the length of the vector with those components.
- tag: documented
- source: https://geckwiki.com/index.php?title=V3Length
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `V3Length 3 4 0` returns a value that is not 5.

### C10

- claim: `V3Normalize`, short form `V3Norm`, takes six arguments: resX, resY and resZ, each a string that holds the name of a variable of the calling script, then vecX, vecY and vecZ (floats). It scales the vector to length 1 and writes the three components into the named variables. It returns nothing. A result variable may be the same variable that supplies an input component.
- tag: documented
- source: https://geckwiki.com/index.php?title=V3Normalize
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After a call with the vector 0, 0, 5 the variable named third does not hold 1.

### C11

- claim: `V3NormalizeEx`, short form `V3NormEx`, does the same as `V3Normalize` with one difference: the three result arguments are script variables written directly, not strings that hold their names.
- tag: documented
- source: https://geckwiki.com/index.php?title=V3NormalizeEx
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A call with quoted variable names in the first three places compiles and fills the variables.

### C12

- claim: The pages of the old vector and quaternion functions mark them as outdated and name the function with `Ex` at the end as the one to use, added in version 6.4.8. The old functions still exist, so scripts that call them keep working.
- tag: documented
- source: https://geckwiki.com/index.php?title=V3Normalize
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=QNormalize (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls `V3Normalize` fails to compile against a release later than 6.4.8.

### C13

- claim: `V3Crossproduct`, short form `V3XProd`, takes resX, resY, resZ (strings: names of variables of the calling script) and then vecAX, vecAY, vecAZ, vecBX, vecBY, vecBZ (floats). It writes the cross product of vector A with vector B into the three named variables.
- tag: documented
- source: https://geckwiki.com/index.php?title=V3Crossproduct
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With A = 1, 0, 0 and B = 0, 1, 0 the result variables do not hold 0, 0, 1.

### C14

- claim: `V3CrossproductEx`, short form `V3XProdEx`, takes the same nine arguments as `V3Crossproduct`, with the three result arguments given as script variables instead of as strings.
- tag: documented
- source: https://geckwiki.com/index.php?title=V3CrossproductEx
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With A = 1, 0, 0 and B = 0, 1, 0 the result variables do not hold 0, 0, 1.

**Quaternions**

### C15

- claim: A quaternion passes through these functions as four separate floats in the order W, X, Y, Z. Results are never returned: they are written into variables that the first arguments name.
- tag: documented
- source: https://geckwiki.com/index.php?title=QFromAxisAngle
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A quaternion function returns its result as an array or as one value.

### C16

- claim: `QFromAxisAngle`, short form `QFromAA`, takes Out_W, Out_X, Out_Y, Out_Z (strings: variable names) and then Axis_X, Axis_Y, Axis_Z and Angle (floats). It writes the quaternion of a turn by Angle about the given axis into the four named variables.
- tag: documented
- source: https://geckwiki.com/index.php?title=QFromAxisAngle
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A turn of angle 0 leaves a quaternion other than W = 1, X = Y = Z = 0 in the variables.

### C17

- claim: `QFromAxisAngleEx`, short form `QFromAAEx`, was added in version 6.4.8. It takes resW, resX, resY, resZ as script variables and then axisX, axisY, axisZ and angle (floats), and does what `QFromAxisAngle` does.
- tag: documented
- source: https://geckwiki.com/index.php?title=QFromAxisAngleEx
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The name does not compile on version 6.4.8.

### C18

- claim: Neither axis-angle page says whether the angle is in degrees or in radians, nor whether the axis must have length 1. The pages of the Euler functions state degrees for their angles.
- tag: documented
- source: https://geckwiki.com/index.php?title=QFromAxisAngle
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A page or an observation gives the unit.

### C19

- claim: `QFromEuler`, short form `QFromE`, takes resW, resX, resY, resZ (strings: variable names), rotX, rotY, rotZ (floats, in degrees) and an optional flag pitchYawOnly that defaults to 0. It writes the quaternion that equals those three rotation angles. With the flag set, only the X and Z angles count, which suits actors: they have no roll.
- tag: documented
- source: https://geckwiki.com/index.php?title=QFromEuler
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the flag set, a non-zero rotY changes the result.

### C20

- claim: `QFromEulerEx`, short form `QFromEEx`, was added in version 6.4.8 and equals `QFromEuler` with the four result arguments given as script variables.
- tag: documented
- source: https://geckwiki.com/index.php?title=QFromEulerEx
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The name does not compile on version 6.4.8.

### C21

- claim: `QToEuler`, short form `QToE`, takes resRotX, resRotY, resRotZ (strings: variable names), quatW, quatX, quatY, quatZ (floats) and the flag pitchYawOnly. It writes the three rotation angles, in degrees, that equal the quaternion. With the flag set it solves for the X and Z angles only.
- tag: documented
- source: https://geckwiki.com/index.php?title=QToEuler
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Converting angles to a quaternion with `QFromEuler` and back does not give the same rotation.

### C22

- claim: `QToEulerEx`, short form `QToEEx`, was added in version 6.4.8 and equals `QToEuler` with the three result arguments given as script variables; its flag pitchYawOnly is optional and defaults to 0.
- tag: documented
- source: https://geckwiki.com/index.php?title=QToEulerEx
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The name does not compile on version 6.4.8.

### C23

- claim: The page of the old `QToEuler` writes its flag without the mark for an optional argument, the page of the new function writes it as optional with default 0. Whether the old form compiles without the flag is not settled by the pages.
- tag: documented
- source: https://geckwiki.com/index.php?title=QToEuler
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=QToEulerEx (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A script that calls `QToEuler` with seven arguments compiles, or does not.

### C24

- claim: `QNormalize`, short form `QNorm`, takes Out_W, Out_X, Out_Y, Out_Z (strings: variable names) and Quat_W, Quat_X, Quat_Y, Quat_Z (floats) and writes the quaternion scaled to length 1 into the named variables.
- tag: documented
- source: https://geckwiki.com/index.php?title=QNormalize
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The four results of a call with 0, 0, 0, 2 are not 0, 0, 0, 1.

### C25

- claim: `QNormalizeEx`, short form `QNormEx`, was added in version 6.4.8 and equals `QNormalize` with the four result arguments given as script variables.
- tag: documented
- source: https://geckwiki.com/index.php?title=QNormalizeEx
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The name does not compile on version 6.4.8.

### C26

- claim: `QMultQuatQuat`, short form `QMultQ`, takes resW, resX, resY, resZ (strings: variable names) and then the eight floats quatAW, quatAX, quatAY, quatAZ, quatBW, quatBX, quatBY, quatBZ. It writes the quaternion product taken as B times A, the second quaternion on the left.
- tag: documented
- source: https://geckwiki.com/index.php?title=QMultQuatQuat
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: For two quaternions that do not commute, the result equals A times B.

### C27

- claim: `QMultQuatQuatEx`, short form `QMultQEx`, was added in version 6.4.8 and equals `QMultQuatQuat` with the four result arguments given as script variables.
- tag: documented
- source: https://geckwiki.com/index.php?title=QMultQuatQuatEx
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The name does not compile on version 6.4.8.

### C28

- claim: `QMultQuatVector3`, short form `QMultV3`, takes resX, resY, resZ (strings: variable names), quatW, quatX, quatY, quatZ and vecX, vecY, vecZ (floats). It turns the vector by the quaternion and writes the turned vector into the three named variables.
- tag: documented
- source: https://geckwiki.com/index.php?title=QMultQuatVector3
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Turning a vector by the quaternion W = 1, X = Y = Z = 0 changes the vector.

### C29

- claim: `QMultQuatVector3Ex`, short form `QMultV3Ex`, was added in version 6.4.8 and takes the same arguments as `QMultQuatVector3` with the three result arguments given as script variables. The old function's page calls the new one better, not merely equal; the pages do not say in what.
- tag: documented
- source: https://geckwiki.com/index.php?title=QMultQuatVector3Ex
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The name does not compile on version 6.4.8.

### C30

- claim: `QInterpolate`, short form `QInt`, takes resW, resX, resY, resZ (strings: variable names), the four floats of quaternion A, the four floats of quaternion B, Ratio (float) and an optional flag useSLI that defaults to 0. It writes a quaternion between A and B. Without the flag it blends the components linearly and normalises the result; with the flag it interpolates along the arc between the two.
- tag: documented
- source: https://geckwiki.com/index.php?title=QInterpolate
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With useSLI set and unset the results are equal for two quaternions far apart at ratio 0.25.

### C31

- claim: `QInterpolateEx`, short form `QIntEx`, was added in version 6.4.8 and equals `QInterpolate` with the four result arguments given as script variables.
- tag: documented
- source: https://geckwiki.com/index.php?title=QInterpolateEx
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The name does not compile on version 6.4.8.

## Open questions

- What `Fmod` does with its third argument, and the sign of the result for negative x.
- Whether `Rand` can return the maximum itself, and what it does when Minimum is above Maximum.
- The angle unit of the axis-angle functions, and the direction of a positive turn.
- Whether Ratio 0 in `QInterpolate` gives quaternion A and 1 gives B, and what a ratio outside 0 to 1 does.
- What the old string-named forms do when a name matches no variable of the calling script.
- The opcodes of these functions. The reference pages state none.
