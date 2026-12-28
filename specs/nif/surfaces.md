---
topic: surfaces
system: nif
status: draft
---

# Surfaces in mesh files

## Scope

What the public descriptions of the format say about how the surface of a shape looks, in the mesh files of Fallout 3 and New Vegas (container version 20.2.0.7, second user version up to 34; the claims call that number the stream): the properties of a shape with their fields and flags, the textures and what each of their channels means, what the alpha does, which side is seen, what changes with the time, and what turns to the camera. The container, the tree and the geometry are in the [README](../../crates/nvdata-nif/README.md) of `nvdata-nif`. Particles, light sources and the surface of land and water are not here.

The sources are about the files. How the game mixes light, textures and colours into one pixel is said by no page that was found. Each of those statements is a hypothesis here, and none was taken from a shader.

## Sources

Nothing is quoted from them. The first is a data file with the fields of each block; names, orders, sizes and numbers were taken from it, and none of its wording.

| Page | Address | Read |
| --- | --- | --- |
| NifTools, the description of the format (GPL-3.0), revision 292bb940 | https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml | 2026-12-26 |
| PyFFI, the pages of BSShaderPPLightingProperty, BSShaderTextureSet, BSShaderNoLightingProperty, SkyShaderProperty, NiAlphaProperty, NiStencilProperty, NiVertexColorProperty and NiTextureTransformController. An older edition of the same description; several of its fields have no meaning yet. | https://pyffi.sourceforge.net/apidocs/pyffi.formats.nif.NifFormat.BSShaderTextureSet-class.html and its neighbours | 2026-12-26 |
| NifTools, the Blender add-on: material properties and shader | https://blender-niftools-addon.readthedocs.io/en/latest/user/features/properties/material.html and https://blender-nif-plugin.readthedocs.io/en/latest/user/features/properties/shader/index.html | 2026-12-26 |
| fopdoc, the record TXST of New Vegas and of Fallout 3 | https://tes5edit.github.io/fopdoc/FalloutNV/Records/TXST.html and https://tes5edit.github.io/fopdoc/Fallout3/Records/TXST.html | 2026-12-26 |
| GECK Wiki, GetTextureSetTexture, GetTextureSetFlag, GetMaterialPropertyValue and DDS (saved copies) | https://geckwiki.com/index.php?title=GetTextureSetTexture&oldid=3734, https://geckwiki.com/index.php?title=GetTextureSetFlag&oldid=31613, https://geckwiki.com/index.php?title=GetMaterialPropertyValue&oldid=37348 and https://geckwiki.com/index.php?title=DDS&oldid=36573 | saved 2026-11-21 |
| Microsoft, the DDS header, cube maps in DDS files and the factors of blending | https://learn.microsoft.com/en-us/windows/win32/direct3ddds/dds-header, https://learn.microsoft.com/en-us/windows/win32/direct3ddds/dds-file-layout-for-cubic-environment-maps and https://learn.microsoft.com/en-us/windows/win32/direct3d9/d3dblend | 2026-12-26 |

The page [Normal Maps](https://cs.uesp.net/wiki/Normal_map) of the makers' wiki for the game before Fallout 3 refuses automated requests and was not read. C18 was settled by the files.

## What is read of each kind of block

"Named" means that the part is there without it, and the reader says so with the block and the reason.

| Kind of block | What the reader does |
| --- | --- |
| `BSShaderPPLightingProperty`, `Lighting30ShaderProperty` with `BSShaderTextureSet`, `BSShaderNoLightingProperty` | Read |
| `SkyShaderProperty`, `TileShaderProperty`, `TallGrassShaderProperty`, `WaterShaderProperty`, `HairShaderProperty`, `DistantLODShaderProperty`, `BSDistantTreeShaderProperty`, `VolumetricFogShaderProperty`, `BSShaderProperty` | Read |
| `NiMaterialProperty`, `NiAlphaProperty`, `NiStencilProperty`, `NiVertexColorProperty`, `NiZBufferProperty`, `NiSpecularProperty`, `NiWireframeProperty`, `NiDitherProperty`, `NiShadeProperty` | Read |
| `NiTextureTransformController`, `NiMaterialColorController`, `NiAlphaController`, `BSMaterialEmittanceMultController`, `BSRefractionStrengthController`, `BSRefractionFirePeriodController`, `BSNiAlphaPropertyTestRefController` on one of these properties | Read, with their curves |
| `NiBillboardNode`, `BSValueNode` | Read by the reader of models: the parts below say how they turn. The reader of figures names it |
| `NiTexturingProperty`, `NiFogProperty` and every other property, `NiFlipController` and every other controller of a property | Named |
| A property of a node, and the first of two properties of one kind | Named (C2, C3) |
| A light or a texture effect of a node | Named |
| A property of a kind that is read, but too short, too long, or with a number that is none | Read as far as it goes, and named. A number that is none is what the description gives as its default |
| A path behind the sixth of a texture set | Named |
| A lit or unlit shader block that ends before its textures, a link to something that is no texture set, a path above 512 bytes in one of these | The file is refused, as before, whatever the rows above say |

## Properties

### C1

- claim: A shape names its properties by a list of links. Each property begins with a name, a list of links to extra data and a link to the first of its controllers.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A block of a property in the game's files that begins in another way.

### C2

- claim: A property of a node counts for every shape below it that has none of its kind. This reader does not do it yet: it names the property.
- tag: hypothesis
- source: none
- method: none: no source states it
- tried: rung 1: the description says of `NiVertexColorProperty` that the root of a file names it for the shapes below, and nothing of the others. Request: nif-surface-node-property
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: No mesh of the game has a property on a node, or one has a shape below it that is drawn without it.

### C3

- claim: Of two properties of one kind on one shape the last counts.
- tag: hypothesis
- source: none
- method: none: no source states it
- tried: rung 1: no page has such a shape
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A mesh of the game with two alike on one shape that is drawn by the first.

## Shader properties

### C4

- claim: Every shader property has in this order behind the fields of C1: 16 bits with 1 for smooth and 0 for flat shading, the number of the shader as 32 bits (C5), two times 32 flags (C11 and C12), and a scale for the environment map from 0 to 10, usually 1. `WaterShaderProperty`, `HairShaderProperty`, `DistantLODShaderProperty`, `BSDistantTreeShaderProperty`, `VolumetricFogShaderProperty` and the plain `BSShaderProperty` have nothing more.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A block of this type in the game's files that these fields do not use up exactly.

### C5

- claim: The numbers of shaders are: 0 tall grass, 1 the usual one, 10 sky, 14 skin, 15 one that is not understood, 17 water, 29 lighting 3.0, 32 tile, 33 without light.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A mesh of the game with another number.

### C6

- claim: `BSShaderPPLightingProperty` goes on with 32 bits for the edges of its textures (C14), a link to a texture set, the strength of its refraction from 0 to 1, the period of a refraction as of fire from 0 to 1000, the most steps of the parallax from 1 to 320, usually 4, and the strength of the parallax from 0 to 10, usually 1. The two numbers of refraction are there above stream 14, the two of parallax above stream 24. `Lighting30ShaderProperty` has the same fields.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A block of this type in the game's files that these fields do not use up exactly.

### C7

- claim: `BSShaderNoLightingProperty` goes on with 32 bits for the edges, the path of one texture, and four numbers above stream 26: two cosines of the angle at which the surface is seen, usually 1 and 0, and what the alpha is multiplied with at each of them, usually 1 and 0.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A block of this type in the game's files that these fields do not use up exactly.

### C8

- claim: `SkyShaderProperty` goes on with 32 bits for the edges, the path of a texture and a number for what it is of the sky: 0 a texture, 1 the glare of the sun, 2 the sky, 3 clouds, 5 stars, 7 the mask of the moon before the stars. `TileShaderProperty` has the edges and a path, `TallGrassShaderProperty` only a path.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A block of this type in the game's files that these fields do not use up exactly.

### C9

- claim: Between the two angles of C7 the multiplier goes evenly from one to the other by the cosine, and it stays what it is beyond them.
- tag: hypothesis
- source: none
- method: none: no source states it
- tried: rung 1: the description gives the two ends only
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A shape without light whose edge fades in another way.

### C10

- claim: No light falls on a shape with `BSShaderNoLightingProperty` or `SkyShaderProperty`. On all others it does.
- tag: hypothesis
- source: none
- method: none: no source states it
- tried: rung 1: the first has it in its name, and the description says nothing of the second
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A sky that a lamp makes brighter.

### C11

- claim: The first 32 flags are, from bit 0: specular light, skinned, low detail, alpha of the vertices, not known, single pass, not used (but see C53), environment map (with the scale of C4), alpha of the texture (needs a `NiAlphaProperty`), not known, face, parallax, not known, no projected shadows, not known, refraction (with its strength), refraction as of fire (with its strength and period), environment map of an eye (without the scale and without fading by light), hair, dynamic alpha, hides a secret on the local map, environment map of a window, billboard of a tree, shadow by a frustum, several textures, textures that change, decal, dynamic decal, parallax with occlusion, glow from outside, shadow map, and test of the depth.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A pair of meshes of the game that differ in one bit only and look the same where the bit has a meaning.

### C12

- claim: The second 32 flags are, from bit 0: writes its depth, land far away, building far away, does not fade, refraction with a tint, colours of the vertices, not known, first light is a point, second light, third light, light by vertex, one scale, follows the slope, billboard and environment map fade by light, no blending with land far away, environment map fades by light, wireframe, selection of V.A.T.S., shown on the local map, colours already multiplied with alpha, no normal map, decal with alpha, no smoothing of edges by alpha. Bits 23 to 31 are not known.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: As for C11.

### C13

- claim: The colours of the vertices count wherever a shape has them, whatever bit 5 of the second flags says. Their alpha counts with bit 3 of the first flags only.
- tag: hypothesis
- source: none
- method: counted in the player's files of both games, 2026-12-27. The bit is set on none of 65,460 parts of New Vegas and on 37 of 55,541 of Fallout 3. Of the parts without it and without a skin 31,524 of 52,418 parts in the light have colours other than white in New Vegas, and 4,564 of 7,710 parts without light; in Fallout 3 it is 30,901 of 46,134 and 3,747 of 6,284. Most parts without light and without a texture have nothing else to show, and of those whose alpha is below 1 at a vertex 3,238 of 3,681 in New Vegas have the bit for the alpha. The colours are not small: walls under a roof of New Vegas have 0.2 to 0.5 at their corners, and this engine draws them that much darker. A count does not say what the game draws, so this stays a hypothesis.
- tried: rung 1: the description names the bits and not what happens without them. rung 2: the count
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A shape of the game with colours at its vertices and without bit 5 that looks the same when they are changed.

### C14

- claim: The number for the edges says whether a texture repeats beyond its edges: 0 not at all, 1 down only, 2 across only, 3 both, which is usual. Where it does not repeat, the outermost row of its pixels goes on.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A mesh of the game with a number above 3.

### C53

- claim: A shape without a shader property is not drawn.
- tag: hypothesis
- source: none
- method: rung 2, 2026-12-28: counted in 23,332 models of the player's files of a Tale of Two Wastelands. 584 shapes without a skin have no shader property. In most folders they have about 14 triangles each, as a box or a rough hull has, and 216 of them are the only shape of their model. Fifteen were looked at in the picture of this engine, which drew them white, twelve of them among the largest outside of effects. They are hulls and a body on a deck chair, a wall across a gate, a wall across the way out of a cave, planes over holes in a roof, the outlines of stones, and pieces inside of rubble and of a bridge. Without them the same places have no hole and nothing that floats. Counted by record in the same files: 216 records of creatures name a part with such a shape, most often a box of 14 cm, and 292 of these creatures are placed. Of the other things that are placed 1,383 statics, 1,127 containers, 787 doors, 708 projectiles, 697 activators and 223 weapons have a model with one. Of the models that are placed four have no other shape that shows. Two of them are force fields without the layers that move, and stand 95 times. Each has a box without a shader, a texture or a controller, and a shape with a shader that its file hides. Their records are doors, 92 of the 95 lead to another place, and no other field stands within thirty metres of 94, so what stands there is a way and no field. Of the 1,188 shapes without a shader in all models 33 have a `NiTexturingProperty` of their own. 14 of these name a picture that is no DDS file, and no archive has one. The other 19, in 14 models, name a texture of the game. They were drawn with it for a try and measured against the other shapes of their models. The one of a door that stands 602 times lies within three centimetres of its leaf, sinks into it, and made a broken line on it, one of a still cannot be seen from any side, and one of a wheel is 1,150 square metres large and has the picture of the wheel for far away. But girders of a rail, a side of a ramp and sheets in a pile of rubble lie free and may belong to what one sees. So such a texture is no sign that a shape is drawn. The blocks of far land have such parts too, which are their water or empty: `far` of `nvengine-places`
- tried: rung 1: a search found only advice for models with a shader that is set wrong. No page that was read says what the games do without one. Request: nif-surface-without-shader
- date: 2026-12-28
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A thing in the game that is seen, and whose shape has no shader property in its file.

## Textures

### C15

- claim: A texture set has a count and that many paths. In a mesh the order is: the colours, the directions with the gloss, the glow or the skin or the hair, the height, the environment, the mask of the environment.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-26
- tried: rung 1; PyFFI has the same six
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A texture set of the game with more than six paths that are not empty.

### C16

- claim: The record of a texture set in a plugin has another order: the colours, the directions with the gloss, the mask of the environment, the glow, the height, the environment. Whoever puts a set of a record on a mesh has to change the places.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetTextureSetTexture&oldid=3734
- method: read; page saved 2026-11-21
- tried: rung 1; fopdoc has the same order for the record of both games
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A record of the game whose third path is a glow map.

### C17

- claim: The alpha of the directions holds the gloss: how strongly each spot shines. The alpha of the colours holds how far each spot lets through what is behind. This is so in New Vegas and in Fallout 3. A set of a record can say that its directions have no gloss.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/TXST.html
- method: read, 2026-12-26
- tried: rung 1; the page of Fallout 3 says the same, the GECK Wiki and the description of the format name the slot after both
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A shape of the game that shines where that alpha is 0.

### C51

- claim: A texture of directions without an alpha has no gloss, so its shape is dull. DXT1 is such a kind.
- tag: hypothesis
- source: none
- method: rung 2, 2026-12-27: counted in the player's files of both games. Of the shapes with the flag for specular light 2,577 in New Vegas have one of 229 such textures, and 3,737 in Fallout 3 one of 131
- tried: rung 1: a search quotes the page "Choose the right DXTC compression algorithm" of the Construction Set Wiki, which is about the game before these two, with the words that the map for specular light is on with DXT3, DXT5 and no compression and off with DXT1. The page does not answer a program, so nobody here has read it. A user of a forum believes the opposite. rung 2: many of the shapes are pavements and rubble. A graphics card gives an alpha of 1 for such a texture, and then they would be as glossy as wet metal. Request: nif-surface-gloss
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A shape of the game with the flag and with its directions in a DXT1 texture that has a spot of light.

### C18

- claim: Red, green and blue of the directions are a vector: each goes from -1 at 0 to 1 at 255. Red points to where the first number of a place in the texture grows, green to where the second one grows, blue out of the surface. Some textures of the games are made with green the other way, and nothing marks them.
- tag: observed
- source: observation:nif-surface-green
- method: rung 2, 2026-12-27: the slopes of the height maps of 25 sets, and whether the slopes of each texture fit together
- tried: rung 1: no page that was read says it for these games
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Slopes that the green channel puts the other way than the height map of the same set.

### C19

- claim: The geometry has two directions for each vertex behind its normals when bit 12 of its flags is set: first all tangents, then all bitangents.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A block of this type in the game's files that these fields do not use up exactly.

### C20

- claim: The first list of C19 points to where the second number of a place in the texture grows, and the second list to where the first one grows. So red goes with the second list and green with the first. Where a texture is mirrored on the mesh, the first list can point the other way.
- tag: observed
- source: observation:nif-surface-tangents
- method: rung 2, 2026-12-27: both lists of 66 million vertices against the places in the texture
- tried: rung 1: the description has the two names and not which way they point
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: high
- falsified-by: A vertex of most meshes of the game that has it the other way round.

### C21

- claim: The third texture is that of the skin for shader 14 or with the flag of a face, that of the hair with the flag of hair, and the glow otherwise.
- tag: observed
- source: observation:nif-surface-third-slot
- method: rung 2, 2026-12-27: the endings of the names of 7,605 textures in that place
- tried: rung 1: the description names all three for the slot
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A mesh of the game with the flag of a face whose third texture is a glow map.

### C22

- claim: The height counts with one of the two flags of parallax only. White is high.
- tag: hypothesis
- source: none
- method: none: no source states it
- tried: rung 1: the flags have their names and the page says no more
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A shape with the flag that looks the same with a height map and without.

### C23

- claim: An environment map is a DDS file with six sides. It has a bit for that and one for each side; the sides follow each other as positive and negative X, Y and Z, each with all its smaller sizes.
- tag: documented
- source: https://learn.microsoft.com/en-us/windows/win32/direct3ddds/dds-file-layout-for-cubic-environment-maps
- method: read, 2026-12-26
- tried: rung 1; the GECK Wiki says that these games use cube maps and in which formats
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An environment map of the game with fewer sides.

### C24

- claim: The environment counts with one of the three flags for it only. The mask says how strongly each spot mirrors, and where a set has no mask the gloss does.
- tag: hypothesis
- source: none
- method: none: no source states it
- tried: rung 1: the names of the flags and of the slot. A second mask by the gloss is told in forums, which are no source. Request: nif-surface-environment
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A shape without a mask that mirrors as strongly where its gloss is 0.

### C25

- claim: The textures for the colours, the glow, the skin, the hair and the environment are stored as colours for a screen, and so are the colours of a material and of the vertices. The directions, the gloss, the height and the mask are numbers and need no curve.
- tag: hypothesis
- source: none
- method: none: no source states it
- tried: rung 1: no page says it. For the last group it follows from what they are
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A mask of the game whose middle grey lets through a fifth and not a half, or a glow colour of 0.5 that is as bright as a texture whose bytes are 188.

## Material

### C26

- claim: `NiMaterialProperty` has a specular colour, a colour of its glow, a glossiness, usually 10, an alpha, and a multiplier of the glow. Files below stream 26 have a colour for the light around and one for direct light in front of them, and files up to stream 21 have no multiplier.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-26
- tried: rung 1; the GECK Wiki lists the same five for New Vegas at https://geckwiki.com/index.php?title=GetMaterialPropertyValue&oldid=37348
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A block of this type in the game's files that these fields do not use up exactly.

### C27

- claim: Specular light needs bit 0 of the first flags. Its strength at a spot is the gloss there, and the glossiness is the exponent: a larger one makes a smaller spot. The specular colour is multiplied with it, but a black one is no colour and counts as white, and one above 1 counts as 1.
- tag: hypothesis
- source: none
- method: rung 1, 2026-12-26: the size. Rung 2, 2026-12-27: how often the colour is black, and above 1
- tried: rung 1: the manual of the Blender add-on says that a larger glossiness makes a sharper and smaller spot, and not by which rule. Rung 2: 39,606 of 43,558 shapes with the flag in New Vegas and 37,954 of 39,617 in Fallout 3 have a black specular colour, and 2,483 and 1,660 textures whose gloss differs from spot to spot are on such shapes alone. If black meant no light, nobody would have seen them. Of all models of a Tale of Two Wastelands installation 7 shapes in 4 files have more than 1, each 255 in all three colours. Three of them are hats whose second model, for a hat on the ground, has 1. Request: nif-surface-gloss
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A shape with a glossiness of 100 whose spot is larger than with 10.

### C28

- claim: The glow is the colour of the glow times its multiplier, and times the third texture where there is one. It is added to the light.
- tag: hypothesis
- source: none
- method: none: no source states it
- tried: rung 1: no page says how they go together. Request: nif-surface-glow
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A shape in the dark with a glow colour of 0 and a glow texture that is seen.

### C29

- claim: The alpha of the material multiplies that of the texture and of the vertices. Without a `NiAlphaProperty` it does nothing.
- tag: hypothesis
- source: none
- method: none: no source states it
- tried: rung 1: the description sends the reader to that property when the alpha is not 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A shape without the property that is seen through.

### C30

- claim: With the flag of a glow from outside, the colour of the glow comes from the place in the world and not from the mesh.
- tag: hypothesis
- source: none
- method: none: no source states it
- tried: rung 1: the flag has a name only. The records of a region and of a room name a light for it. A tutorial of the editor says what a placed effect gets, claims C37 and C38 of [rooms and lamps](../light/rooms-and-lamps.md), and names no flag. Counted in a Tale of Two Wastelands installation: of 14,250 placed beams of light whose model has the flag 13,241 name a lamp or a region
- date: 2026-12-28
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A shape with the flag that glows alike in two places with different lights.

## Alpha

### C31

- claim: The 16 flags of `NiAlphaProperty` are: bit 0 mixes, bits 1 to 4 the factor of the shape, bits 5 to 8 the factor of what is behind, bit 9 tests, bits 10 to 12 the comparison, bit 13 not sorted, bit 14 made for one thing alone, bit 15 its threshold comes from outside. Behind them is a threshold of 8 bits. The factors are: 0 one, 1 nothing, 2 the colour of the shape, 3 the rest of it to 1, 4 the colour behind, 5 its rest, 6 the alpha of the shape, 7 its rest, 8 the alpha behind, 9 its rest, 10 the smaller one of the alpha of the shape and the rest of that behind. The comparisons are: 0 always, 1 less, 2 equal, 3 less or equal, 4 greater, 5 not equal, 6 greater or equal, 7 never.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A mesh of the game with a factor above 10.

### C32

- claim: The pixel becomes the shape times its factor plus what is behind times the other. Both are the numbers of the screen, from 0 to 1, and not the light that they stand for: white with an alpha of 0.1 over black is 0.1. That counts for a shape that is added too. The alpha of the shape is compared with the threshold divided by 255, and nothing is drawn where that fails.
- tag: hypothesis
- source: none
- method: none: no source states it
- tried: rung 1: it is what the graphics interface of that time does with such numbers. That the game hands them on is a guess, and so is what they are mixed in. Request: nif-surface-mixture
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A shape with the factors 6 and 0 that darkens what is behind it, or white with an alpha of 0.5 over black that is brighter than 0.6.

### C33

- claim: A shape with both is tested first, and what is left of it is mixed.
- tag: hypothesis
- source: none
- method: none: no source states it
- tried: rung 1: no page has both. Request: nif-surface-alpha-both
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The edge of such a shape has only full pixels and none.

## Sides

### C34

- claim: The 16 flags of `NiStencilProperty` are: bit 0 turns the stencil on, bits 1 to 3, 4 to 6 and 7 to 9 what is done when it fails, when the depth fails and when both pass, bits 10 and 11 the sides that are drawn, bits 12 to 14 the comparison. Behind them are a number to compare with and a mask, 32 bits each. The sides are: 0 as the program chooses, 1 the front, 2 the back, 3 both. The comparisons are: 0 never, 1 less, 2 equal, 3 less or equal, 4 greater, 5 not equal, 6 greater or equal, 7 always. The deeds are: 0 keep, 1 set to 0, 2 set to the number, 3 one more, 4 one less, 5 turn all bits.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A block of this type in the game's files that these fields do not use up exactly.

### C35

- claim: For 0, and without the property, the game draws the front only.
- tag: hypothesis
- source: none
- method: none: no source states it
- tried: rung 1: the description says that the program chooses between the front and both
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A shape without the property that is seen from behind.

## Colours of the vertices

### C36

- claim: The 16 flags of `NiVertexColorProperty` are: bits 0 to 2 not explained, bit 3 which light counts (0 the glow only, 1 all), bits 4 and 5 what the colours of the vertices replace: 0 nothing, 1 the glow of the material, 2 its colour in the light. Without the property it is all light and 2.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A block of this type in the game's files that these fields do not use up exactly.

## Depth and the small properties

### C37

- claim: The 16 flags of `NiZBufferProperty` are: bit 0 hides the shape behind nearer things, bit 1 lets it hide things behind it, bits 2 to 4 the comparison of the depths, with the numbers of C31.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A block of this type in the game's files that these fields do not use up exactly.

### C38

- claim: Bit 31 of the first flags and bit 0 of the second flags of the shader say the same as the first two of C37. Where a shape has both properties the flags of the shader count.
- tag: hypothesis
- source: none
- method: none: no source states it
- tried: rung 1: the bits have these names on both sides, and no page says which one wins
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A shape with a shader without these bits that hides things behind it.

### C39

- claim: `NiSpecularProperty`, `NiWireframeProperty`, `NiDitherProperty` and `NiShadeProperty` have 16 bits each, with 1 for on (smooth in the last) and 0 for off.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A block of this type in the game's files that these fields do not use up exactly.

## What changes with the time

### C40

- claim: Each controller has a link to the next one, 16 flags, a frequency, usually 1, a phase, usually 0, a start, a stop and a link to its target. The flags are: bit 0 whether its time begins with the program or with itself, bits 1 and 2 what comes after the stop (0 again from the start, 1 back and forth, 2 it stays), bit 3 active, bit 4 backwards, bit 5 moved by a sequence of the file, bit 6 its time is scaled, bit 7 always brought up to date. The controllers of this list have a link to an interpolator behind that. A start that is the largest number, or a stop that is the lowest, stands for one that nobody set.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A block of this type in the game's files that these fields do not use up exactly.

### C41

- claim: Behind the interpolator, `NiTextureTransformController` has a byte that says whether the slot is one of the shader, the slot as 32 bits and what it changes as 32 bits: 0 the move across, 1 the move down, 2 the turn, 3 the scale across, 4 the scale down. `NiMaterialColorController` has 16 bits for the colour: 0 for the light around, 1 for direct light, 2 specular, 3 the glow. `NiAlphaController` (the alpha of the material), `BSMaterialEmittanceMultController` (the multiplier of the glow), `BSRefractionStrengthController`, `BSRefractionFirePeriodController` and `BSNiAlphaPropertyTestRefController` (the threshold) have nothing more.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A block of this type in the game's files that these fields do not use up exactly.

### C42

- claim: The time of a controller is the time of the game times the frequency plus the phase. Past the stop it begins again at the start, runs back, or stays, as bits 1 and 2 say. One that runs backwards gives the start plus the stop minus that. One that a sequence of the file moves has no time of its own, and one that is not active stays as it is.
- tag: hypothesis
- source: none
- method: none: no source states it
- tried: rung 1: the names of the fields only. Request: nif-surface-texture-move
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A texture that moves with a frequency of 2 and is as fast as one with 1.

### C43

- claim: A move of 1 is one whole texture. It is added to the place in the texture, so what is seen goes the other way. The scale and the turn have their fixed point in the middle of the texture. The change is the same for all textures of the shape, whatever the slot.
- tag: hypothesis
- source: none
- method: none: no source states it
- tried: rung 1: the names only. Request: nif-surface-texture-move
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A texture that is seen to go towards larger numbers while the move grows.

### C52

- claim: The sequence with the name `SpecialIdle` of a mesh always runs, until something plays another one. So what it keeps the same all the time is how the shape looks at rest, and not what the material says.
- tag: hypothesis
- source: none
- method: rung 2, 2026-12-27: counted in the player's files of both games. 74 shapes of New Vegas and 30 of Fallout 3 have an alpha that such a sequence gives. Three of them have an alpha of 0 in their material and begin the sequence with 1. One of the three is a lit window of New Vegas, whose two other sequences keep it at 1 and at 0, so they switch it on and off
- tried: rung 1: a search quotes the forum of a site for mods with the words that this sequence runs all the time, and a forum is no source. What switches the window, and at which hours, is not known
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The window in the game, where nothing has played a sequence, that is dark.

### C53

- claim: The angle at which a shape without light is seen counts for its alpha only with bit 6 of the first flags. Without it the four numbers of C7 say nothing.
- tag: hypothesis
- source: none
- method: rung 2, 2026-12-28: counted in every mesh of a Tale of Two Wastelands installation, 32,537 files with the ones of the archives. Of 2,054 shapes without light that have angles of their own 1,531 have the bit. Of 8,478 with the usual angles 1 and 0 it is 271, although their alpha at the second angle is less than at the first one. By the words in the paths, 323 of 326 signs and 1,033 of 1,035 screens are without it, and 277 of 546 kinds of smoke, mist and dust have it `[observed]`
- tried: rung 1: the description of the format calls the bit not used. For the effects of a later game it has a bit with the same number whose name says that the fade counts, which is no proof for these games. The result of a search says of another engine that it reads this bit so. Its code was not opened, and it would be no proof either. Request: nif-angle-flag
- date: 2026-12-28
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A shape without the bit whose alpha changes in the game when one walks around it, or one with it whose alpha stays.

## What turns to the camera

### C44

- claim: `NiBillboardNode` is a node with 16 bits behind its fields that say how it turns: 0, 2, 3 and 4 in all directions to the camera, 1 and 9 about the axis that is up, 5 about its own Z axis. One file of an add-on of Fallout 3 has 10, which is not understood.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A mesh of the game with another number.

### C45

- claim: `BSValueNode` is a node with a number of 32 bits and one byte of flags behind its fields. Bit 0 of them makes it a billboard about the Z axis of the world, bit 1 adjusts it by the player.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A block of this type in the game's files that these fields do not use up exactly.

### C46

- claim: The front of such a node is its positive Z axis when it turns in all directions, and its negative Y axis when it turns about one. It turns about its own origin, and the innermost one counts.
- tag: hypothesis
- source: none
- method: none: no source states it
- tried: rung 1: no page says which side is the front. Request: nif-surface-billboard
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A billboard of the game that shows its back to the camera by this rule.

## Refraction and decals

### C47

- claim: A shape with one of the two flags of refraction shows what is behind it, moved by its directions and its strength. The period lets it flicker.
- tag: hypothesis
- source: none
- method: none: no source states it
- tried: rung 1: the description calls the strength an amount of distortion that follows no law of nature, and names the directions for the same flag of a later game
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A shape with the flag that is not transparent.

### C48

- claim: A shape with one of the three flags of a decal is drawn onto what lies behind it at the same place, without flicker, and does not hide anything itself.
- tag: hypothesis
- source: none
- method: none: no source states it
- tried: rung 1: the flags have a name only
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A decal of the game that lies clearly in front of its wall and needs no such rule.

## Fallout 3 and New Vegas

### C49

- claim: The files of both games have the same container and the same second user versions: 14, 21, 24 to 28 and 30 to 34. Only 16 is told of Fallout 3 alone. The fields of a property depend on that number and not on the game, so one reader serves both.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A file of one of the games that reads only by a rule for the other.

### C50

- claim: Both games draw the same surface alike.
- tag: hypothesis
- source: none
- method: none: no source states it
- tried: rung 1: no page that was read names a difference; the record of a texture set is described alike for both
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A mesh that both games have and draw differently in the same light.

## Open questions

- Whether bit 5 of `NiZBufferProperty` belongs to the comparison: the description says both three and four bits.
- What the number of a `BSValueNode` is for. The reader passes over it.
- What the unknown bits of C11 and C12 do, and shader 15.
- What bit 24 of the first flags does to the first two textures. The description says that they become nothing.
- Whether a shape with bit 20 of the second flags has light by its normals only.
- What the names of materials in a shape do. They are a list in the shape itself, and the reader passes over them.
- What `BSOrderedNode` and `NiSortAdjustNode` change in the order in which mixed parts are drawn. The first is read as a plain node, and the second is named with all that is below it.
- Whether Fallout 3 has files of the older container 20.0.0.4, which the description tells of. This reader refuses them.
- Places for decals of blood (`BSDecalPlacementVectorExtraData`) are extra data, which the reader passes over.
