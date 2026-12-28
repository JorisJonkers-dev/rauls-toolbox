// SPDX-License-Identifier: GPL-3.0-only

//! The material of a part from the surface that its file gives it. What follows from the flags of a file
//! is in `specs/nif/surfaces.md`, and the claims here are those of that spec.

use bevy::color::{ColorToComponents, LinearRgba, Srgba};
use nvdata_nif::model::ModelPart;
use nvdata_nif::surface::{
    self, AlphaRule, Lighting, Shader, ShaderFlag, ShaderKind, Sides, Surface, VertexRole,
};

use crate::figure::matrix;
use crate::material::{
    Compare, Cut, Decal, DepthUse, Facing, Fade, Gloss, Glow, Material, MaterialTexture, Mirror,
    MirrorLike, Mixture, Parallax, Refraction, Shading, TextureRole, VertexUse,
};
use crate::texture::{Edges, TextureKind};

/// The number of the shader for skin (claim C5).
const SKIN: u32 = 14;

/// The three flags for a picture of the surroundings (claim C24).
const MIRRORS: [ShaderFlag; 3] = [
    ShaderFlag::ENVIRONMENT,
    ShaderFlag::EYE_ENVIRONMENT,
    ShaderFlag::WINDOW_ENVIRONMENT,
];

pub(crate) fn material(part: &ModelPart) -> Material {
    let surface = part.whole_surface();
    let mut material = Material {
        shading: surface.shader.as_ref().map_or(Shading::Lit, shading),
        sides: match surface.stencil.map(surface::Stencil::sides) {
            // Claim C35.
            None | Some(Sides::Usual) => Sides::Front,
            Some(sides) => sides,
        },
        stencil: surface.stencil.filter(|stencil| stencil.is_on()),
        depth: depth(&surface),
        wireframe: is_on(surface.wireframe, false),
        flat: !is_on(surface.shade, true),
        glow_only: surface
            .vertex_colours
            .is_some_and(surface::VertexColours::glow_only),
        facing: part.billboard.map(|billboard| Facing {
            turns: billboard.kind.turns(),
            place: matrix(&billboard.place),
        }),
        ..Material::default()
    };
    if let Some(rule) = surface.alpha {
        alpha(&mut material, rule);
    }
    let colours = surface.material.unwrap_or_default();
    material.alpha = colours.alpha.clamp(0.0, 1.0);
    material.glow = Glow {
        colour: linear(colours.glow),
        strength: colours.glow_scale,
        from_outside: false,
    };
    if let Some(shader) = &surface.shader {
        by_shader(&mut material, shader);
        // Claims C27 and C39.
        let glossy = shader.kind.is_lit() && shader.flags.has(ShaderFlag::SPECULAR);
        material.gloss = (glossy && is_on(surface.specular, true)).then(|| Gloss {
            // Some models have 255 where 1 is meant.
            colour: linear(colours.specular.map(|part| part.clamp(0.0, 1.0))),
            sharpness: colours.glossiness,
        });
        material.vertices = part.colours.is_some().then(|| VertexUse {
            role: surface
                .vertex_colours
                .and_then(surface::VertexColours::role)
                .unwrap_or(VertexRole::Light),
            // The models of the sky do not have the flag, and their corners say where a cloud ends: claims C41 and C42 of
            // `specs/weather/weather-climate-and-day.md`.
            alpha: shader.flags.has(ShaderFlag::VERTEX_ALPHA)
                || matches!(shader.kind, ShaderKind::Sky(..)),
        });
        material.textures = textures(shader, part);
    }
    material.motions = surface.motions;
    material
}

/// Whether a small property is on (claim C39).
fn is_on(property: Option<u16>, without: bool) -> bool {
    property.map_or(without, |flags| flags & 1 != 0)
}

/// `[hypothesis]`: the colours of a material are stored like those of a texture (claim C25).
fn linear([r, g, b]: [f32; 3]) -> [f32; 3] {
    LinearRgba::from(Srgba::rgb(r, g, b)).to_f32_array_no_alpha()
}

fn shading(shader: &Shader) -> Shading {
    let flags = shader.flags;
    match shader.kind {
        ShaderKind::NoLighting(..) => Shading::Unlit,
        ShaderKind::Sky(_, object) => Shading::Sky(object),
        ShaderKind::Tile(_) => Shading::Tile,
        ShaderKind::TallGrass => Shading::TallGrass,
        ShaderKind::Water => Shading::Water,
        ShaderKind::Hair => Shading::Hair,
        ShaderKind::DistantLod | ShaderKind::DistantTree => Shading::Distant,
        ShaderKind::VolumetricFog => Shading::Fog,
        ShaderKind::Lighting(_) | ShaderKind::Lighting30(_) | ShaderKind::Plain => {
            if shader.number == SKIN || flags.has(ShaderFlag::FACE) {
                Shading::Skin
            } else if flags.has(ShaderFlag::HAIR) {
                Shading::Hair
            } else if flags.any(&[ShaderFlag::DISTANT_LAND, ShaderFlag::DISTANT_BUILDING]) {
                Shading::Distant
            } else {
                Shading::Lit
            }
        }
    }
}

/// Claims C31 to C33.
fn alpha(material: &mut Material, rule: AlphaRule) {
    material.mixture = rule.mixture().map(|[own, behind]| Mixture {
        // The reader names a file with a factor that is none.
        own: own.unwrap_or(Mixture::USUAL.own),
        behind: behind.unwrap_or(Mixture::USUAL.behind),
    });
    let test = rule.test().filter(|test| *test != Compare::Always);
    material.cut = test.map(|test| Cut {
        test,
        threshold: f32::from(rule.threshold) / 255.0,
    });
    material.unsorted = rule.unsorted();
}

/// Claim C38: the flags of the shader count before the property.
fn depth(surface: &Surface) -> DepthUse {
    let usual = DepthUse::default();
    let property = surface.depth;
    let own = property.map_or(usual, |depth| DepthUse {
        hidden: depth.is_hidden(),
        hides: depth.hides(),
        test: depth.test(),
    });
    let flags = surface.shader.as_ref().map(|shader| shader.flags);
    flags.map_or(own, |flags| DepthUse {
        hidden: flags.has(ShaderFlag::DEPTH_TEST),
        hides: flags.has(ShaderFlag::DEPTH_WRITE),
        test: own.test,
    })
}

/// What the flags and the numbers of the shader say.
fn by_shader(material: &mut Material, shader: &Shader) {
    let flags = shader.flags;
    let lighting = match shader.kind {
        ShaderKind::Lighting(lighting) | ShaderKind::Lighting30(lighting) => lighting,
        _ => Lighting::default(),
    };
    material.number = shader.number;
    material.flags = flags;
    material.flat |= shader.shade & 1 == 0;
    material.wireframe |= flags.has(ShaderFlag::WIREFRAME);
    material.glow.from_outside = flags.has(ShaderFlag::OUTSIDE_GLOW);
    material.mirror = flags.any(&MIRRORS).then(|| {
        let eye = flags.has(ShaderFlag::EYE_ENVIRONMENT);
        Mirror {
            like: if eye {
                MirrorLike::Eye
            } else if flags.has(ShaderFlag::WINDOW_ENVIRONMENT) {
                MirrorLike::Window
            } else {
                MirrorLike::Metal
            },
            // An eye has neither (claim C11).
            strength: if eye { 1.0 } else { shader.environment_scale },
            fades_in_the_dark: !eye
                && flags.any(&[
                    ShaderFlag::ENVIRONMENT_LIGHT_FADE,
                    ShaderFlag::BILLBOARD_LIGHT_FADE,
                ]),
        }
    });
    // Claim C22.
    let occlusion = flags.has(ShaderFlag::PARALLAX_OCCLUSION);
    material.parallax = (occlusion || flags.has(ShaderFlag::PARALLAX)).then_some(Parallax {
        steps: lighting.parallax_passes,
        depth: lighting.parallax_scale,
        hides_itself: occlusion,
    });
    // Claim C47.
    let fire = flags.has(ShaderFlag::FIRE_REFRACTION);
    material.refraction = (fire || flags.has(ShaderFlag::REFRACTION)).then(|| Refraction {
        strength: lighting.refraction_strength,
        flicker: fire.then_some(lighting.refraction_period),
        tinted: flags.has(ShaderFlag::REFRACTION_TINT),
    });
    // Claim C48.
    material.decal = if flags.has(ShaderFlag::DYNAMIC_DECAL) {
        Some(Decal::Dynamic)
    } else if flags.any(&[ShaderFlag::DECAL, ShaderFlag::ALPHA_DECAL]) {
        Some(Decal::Fixed)
    } else {
        None
    };
    // Claim C53.
    if let ShaderKind::NoLighting(_, fade) = shader.kind
        && flags.has(ShaderFlag::FADES_BY_ANGLE)
        && fade.is_there()
    {
        material.fade = Some(Fade {
            cosines: [fade.start, fade.stop],
            alphas: [fade.start_alpha, fade.stop_alpha],
        });
    }
}

/// The textures by their slots (claims C15, C21 and C25).
fn textures(shader: &Shader, part: &ModelPart) -> Vec<MaterialTexture> {
    let third = match shading(shader) {
        Shading::Skin => TextureRole::Skin,
        Shading::Hair => TextureRole::Hair,
        _ => TextureRole::Glow,
    };
    let roles = [
        TextureRole::Colour,
        TextureRole::Direction,
        third,
        TextureRole::Height,
        TextureRole::Surroundings,
        TextureRole::MirrorMask,
    ];
    let edges = shader.kind.edges();
    let edges = Edges {
        across: edges.across(),
        down: edges.down(),
    };
    let textures = roles.into_iter().enumerate().filter_map(|(slot, role)| {
        Some(MaterialTexture {
            role,
            path: in_the_data_folder(part.texture(slot)?).to_owned(),
            kind: match role {
                TextureRole::Colour | TextureRole::Glow | TextureRole::Skin | TextureRole::Hair => {
                    TextureKind::colours(edges)
                }
                TextureRole::Direction | TextureRole::Height | TextureRole::MirrorMask => {
                    TextureKind::values(edges)
                }
                TextureRole::Surroundings => TextureKind::Surroundings,
            },
            image: None,
        })
    });
    textures.collect()
}

/// The path of a texture below the data folder. The blocks of far land of the game name that folder too: `[observed]`, row
/// `game-lod-terrain-block-nif` of `notices/lodwright-rs/provenance/sources.toml`. It is left out only before the folder of
/// the textures, so a path that means a folder of that name inside the data folder stays as it is.
fn in_the_data_folder(path: &str) -> &str {
    const DATA: &str = "data";
    const TEXTURES: &str = "textures";
    let below = |path: &str, folder: &str| {
        let (first, _) = path.split_at_checked(folder.len())?;
        let rest = first.eq_ignore_ascii_case(folder).then_some(folder.len())?;
        let slashes = path[rest..]
            .bytes()
            .take_while(|byte| b"/\\".contains(byte));
        Some(rest + slashes.count()).filter(|end| *end > rest)
    };
    match below(path, DATA).map(|end| &path[end..]) {
        Some(rest) if below(rest, TEXTURES).is_some() => rest,
        _ => path,
    }
}

#[cfg(test)]
mod tests {
    use bevy::math::Vec3;
    use nvdata_nif::model::Transform;
    use nvdata_nif::surface::{
        Billboard, BillboardKind, Depth, Factor, ShaderFlags, Stencil, Turns, VertexColours,
    };

    use super::*;
    use crate::material::{Feature, Features};

    /// The material of a surface with these flags, the first 32 and the second.
    fn with(flags: &[ShaderFlag], kind: ShaderKind, change: impl FnOnce(&mut Surface)) -> Material {
        let flags = flags
            .iter()
            .fold(ShaderFlags::default(), |all, flag| all.with(*flag));
        let mut surface = Surface {
            shader: Some(Shader {
                flags,
                environment_scale: 0.5,
                kind,
                ..Shader::default()
            }),
            ..Surface::default()
        };
        change(&mut surface);
        Material::of(&ModelPart {
            surface: Some(surface),
            ..ModelPart::default()
        })
    }

    fn lit(flags: &[ShaderFlag]) -> Material {
        let lighting = Lighting {
            refraction_strength: 0.25,
            refraction_period: 9,
            parallax_passes: 8.0,
            parallax_scale: 2.0,
            ..Lighting::default()
        };
        with(flags, ShaderKind::Lighting(lighting), |_| {})
    }

    #[test]
    fn a_plain_part_asks_for_nothing_beyond_a_plain_picture() {
        let plain = Material::of(&ModelPart::default());
        assert_eq!(plain.features(), Features::default());
        assert_eq!(plain.depth, DepthUse::default());
        assert_eq!((plain.shading, plain.sides), (Shading::Lit, Sides::Front));
        assert_eq!(Material::default().features(), Features::default());
        // The short fields of a part that code made are in its material too.
        let short = Material::of(&ModelPart {
            unlit: true,
            double_sided: true,
            alpha: nvdata_nif::model::Alpha {
                blend: true,
                test: None,
            },
            colours: Some(vec![[1.0; 4]]),
            ..ModelPart::default()
        });
        assert_eq!((short.shading, short.sides), (Shading::Unlit, Sides::Both));
        assert_eq!(short.mixture, Some(Mixture::USUAL));
        assert_eq!(short.vertices.unwrap().role, VertexRole::Light);
        assert!(!short.features().has(Feature::Blank));
        let nothing = Material::of(&ModelPart {
            unlit: true,
            ..ModelPart::default()
        });
        let blank: Features = [Feature::Blank].into_iter().collect();
        assert_eq!(nothing.features(), blank);
    }

    #[test]
    fn each_flag_of_a_shader_gives_what_it_stands_for() {
        let flags = [ShaderFlag::SPECULAR, ShaderFlag::DEPTH_TEST];
        let glossy = lit(&flags);
        let gloss = Gloss {
            colour: [1.0; 3],
            sharpness: 10.0,
        };
        assert_eq!(glossy.gloss, Some(gloss));
        assert!(glossy.depth.hidden && !glossy.depth.hides);

        let mirror = |flags: &[ShaderFlag]| {
            let one = lit(flags).mirror.unwrap();
            (one.like, one.strength, one.fades_in_the_dark)
        };
        let fade = ShaderFlag::ENVIRONMENT_LIGHT_FADE;
        let metal = mirror(&[ShaderFlag::ENVIRONMENT, fade]);
        assert_eq!(metal, (MirrorLike::Metal, 0.5, true));
        let eye = mirror(&[ShaderFlag::EYE_ENVIRONMENT, fade]);
        assert_eq!(eye, (MirrorLike::Eye, 1.0, false));
        let window = mirror(&[ShaderFlag::WINDOW_ENVIRONMENT]);
        assert_eq!(window, (MirrorLike::Window, 0.5, false));

        let deep = lit(&[ShaderFlag::PARALLAX_OCCLUSION]).parallax;
        let expected = Parallax {
            steps: 8.0,
            depth: 2.0,
            hides_itself: true,
        };
        assert_eq!(deep, Some(expected));
        let refraction = |flags: &[ShaderFlag]| lit(flags).refraction.unwrap();
        let fire = refraction(&[ShaderFlag::FIRE_REFRACTION, ShaderFlag::REFRACTION_TINT]);
        let expected = Refraction {
            strength: 0.25,
            flicker: Some(9),
            tinted: true,
        };
        assert_eq!(fire, expected);
        assert_eq!(refraction(&[ShaderFlag::REFRACTION]).flicker, None);

        assert_eq!(lit(&[ShaderFlag::DECAL]).decal, Some(Decal::Fixed));
        let dynamic = lit(&[ShaderFlag::DECAL, ShaderFlag::DYNAMIC_DECAL]);
        assert_eq!(dynamic.decal, Some(Decal::Dynamic));
        assert!(lit(&[ShaderFlag::OUTSIDE_GLOW]).glow.from_outside);
        assert!(lit(&[ShaderFlag::WIREFRAME]).wireframe);
        for (flag, shading) in [
            (ShaderFlag::FACE, Shading::Skin),
            (ShaderFlag::HAIR, Shading::Hair),
            (ShaderFlag::DISTANT_BUILDING, Shading::Distant),
        ] {
            assert_eq!(lit(&[flag]).shading, shading);
        }
        // Without a flag there is nothing of it.
        let none = lit(&[]);
        assert_eq!((none.gloss, none.mirror, none.decal), (None, None, None));
        assert_eq!((none.parallax, none.refraction), (None, None));
    }

    #[test]
    fn a_spot_of_light_is_not_brighter_than_white() {
        let gloss = |specular| {
            let kind = ShaderKind::Lighting(Lighting::default());
            with(&[ShaderFlag::SPECULAR], kind, |surface| {
                surface.material = Some(surface::Material {
                    specular,
                    ..surface::Material::default()
                });
            })
            .gloss
        };
        assert_eq!(gloss([255.0; 3]), gloss([1.0; 3]));
        assert_eq!(gloss([255.0, 0.5, -1.0]), gloss([1.0, 0.5, 0.0]));
        assert_ne!(gloss([0.5; 3]), gloss([1.0; 3]));
    }

    #[test]
    fn the_properties_give_the_rest() {
        let kind = ShaderKind::Lighting(Lighting::default());
        let material = with(&[ShaderFlag::SPECULAR], kind, |surface| {
            surface.material = Some(surface::Material {
                specular: [1.0, 0.0, 0.5],
                glow: [0.5, 0.0, 0.0],
                glossiness: 25.0,
                alpha: 0.5,
                glow_scale: 3.0,
                ..surface::Material::default()
            });
            surface.alpha = Some(AlphaRule {
                // Mixed by 1 and 1, tested with "less", and not sorted.
                flags: 1 | 1 << 9 | 1 << 10 | 1 << 13,
                threshold: 51,
            });
            surface.stencil = Some(Stencil {
                flags: 1 | 2 << 10,
                ..Stencil::default()
            });
            surface.depth = Some(Depth { flags: 4 << 2 });
            surface.vertex_colours = Some(VertexColours { flags: 1 << 4 });
            surface.shade = Some(0);
        });
        let gloss = material.gloss.unwrap();
        assert!((gloss.colour[2] - 0.214).abs() < 0.001, "{gloss:?}");
        assert!((gloss.sharpness - 25.0).abs() < f32::EPSILON);
        assert!((material.glow.strength - 3.0).abs() < f32::EPSILON);
        assert!((material.alpha - 0.5).abs() < f32::EPSILON);
        let added = Mixture {
            own: Factor::One,
            behind: Factor::One,
        };
        assert_eq!(material.mixture, Some(added));
        let cut = Cut {
            test: Compare::Less,
            threshold: 0.2,
        };
        assert_eq!(material.cut, Some(cut));
        assert!(material.unsorted && material.flat && material.glow_only);
        assert_eq!(material.sides, Sides::Back);
        assert_eq!(material.stencil.unwrap().sides(), Sides::Back);
        // The shader says that nothing hides it, and the property how depths compare.
        let expected = DepthUse {
            hidden: false,
            hides: false,
            test: Compare::Greater,
        };
        assert_eq!(material.depth, expected);
        let asks = material.features();
        for feature in [
            Feature::Gloss,
            Feature::Glow,
            Feature::GlowOnly,
            Feature::Alpha,
            Feature::Mixture,
            Feature::Cut,
            Feature::CutAndMixture,
            Feature::Unsorted,
            Feature::BackOnly,
            Feature::Depth,
            Feature::Stencil,
            Feature::Flat,
        ] {
            assert!(asks.has(feature), "{feature:?}");
        }
        assert_eq!(asks.iter().count(), 12);

        // The switch for specular light, and a surface without a shader, whose depth is that of the property.
        let dull = with(&[ShaderFlag::SPECULAR], kind, |surface| {
            surface.specular = Some(0);
        });
        assert_eq!(dull.gloss, None);
        let bare = with(&[], kind, |surface| {
            surface.shader = None;
            surface.depth = Some(Depth { flags: 1 | 3 << 2 });
        });
        assert!(bare.depth.hidden && !bare.depth.hides);
    }

    #[test]
    fn each_type_of_shader_has_its_shading_and_a_fade_only_when_it_does_something() {
        let edges = surface::Edges::REPEAT;
        let of = |kind| with(&[], kind, |_| {});
        for (kind, shading) in [
            (ShaderKind::Sky(edges, 3), Shading::Sky(3)),
            (ShaderKind::Tile(edges), Shading::Tile),
            (ShaderKind::TallGrass, Shading::TallGrass),
            (ShaderKind::Water, Shading::Water),
            (ShaderKind::Hair, Shading::Hair),
            (ShaderKind::DistantLod, Shading::Distant),
            (ShaderKind::DistantTree, Shading::Distant),
            (ShaderKind::VolumetricFog, Shading::Fog),
            (ShaderKind::Plain, Shading::Lit),
        ] {
            assert_eq!(of(kind).shading, shading);
        }
        let fade = surface::Fade {
            stop_alpha: 0.0,
            ..surface::Fade::default()
        };
        let falls = |kind| with(&[ShaderFlag::FADES_BY_ANGLE], kind, |_| {});
        let unlit = falls(ShaderKind::NoLighting(edges, fade));
        let expected = Fade {
            cosines: [1.0, 0.0],
            alphas: [1.0, 0.0],
        };
        assert_eq!(
            (unlit.shading, unlit.fade),
            (Shading::Unlit, Some(expected))
        );
        let without = ShaderKind::NoLighting(edges, surface::Fade::default());
        assert_eq!(falls(without).fade, None);
        // Most signs have such numbers and no flag for them, and stay as they are when they are seen from the side.
        assert_eq!(of(ShaderKind::NoLighting(edges, fade)).fade, None);
    }

    #[test]
    fn a_texture_is_of_the_kind_that_its_slot_asks_for() {
        let part = |flags, number| {
            let edges = surface::Edges(2);
            ModelPart {
                textures: (0..6).map(|slot| format!("made/{slot}.dds")).collect(),
                surface: Some(Surface {
                    shader: Some(Shader {
                        number,
                        flags,
                        kind: ShaderKind::Lighting(Lighting {
                            edges,
                            ..Lighting::default()
                        }),
                        ..Shader::default()
                    }),
                    ..Surface::default()
                }),
                ..ModelPart::default()
            }
        };
        let of = |part: &ModelPart| {
            let textures = Material::of(part).textures.into_iter();
            textures
                .map(|texture| (texture.role, texture.path, texture.kind))
                .collect::<Vec<_>>()
        };
        let edges = Edges {
            across: true,
            down: false,
        };
        let (colour, values) = (TextureKind::ColourTo(edges), TextureKind::ValuesTo(edges));
        let expected = |third| {
            [
                (TextureRole::Colour, colour),
                (TextureRole::Direction, values),
                (third, colour),
                (TextureRole::Height, values),
                (TextureRole::Surroundings, TextureKind::Surroundings),
                (TextureRole::MirrorMask, values),
            ]
        };
        let hair = ShaderFlags::default().with(ShaderFlag::HAIR);
        for (flags, number, third) in [
            (ShaderFlags::default(), 1, TextureRole::Glow),
            (ShaderFlags::default(), SKIN, TextureRole::Skin),
            (hair, 1, TextureRole::Hair),
        ] {
            let read = of(&part(flags, number));
            for (slot, (read, expected)) in read.iter().zip(expected(third)).enumerate() {
                let path = format!("made/{slot}.dds");
                assert_eq!(*read, (expected.0, path, expected.1));
            }
            assert_eq!(read.len(), 6);
        }
        // Nobody looks at a height or at surroundings without their flag.
        let without = Material::of(&part(ShaderFlags::default(), 1)).features();
        assert!(!without.has(Feature::Parallax) && !without.has(Feature::Mirror));
        assert!(without.has(Feature::Directions) && without.has(Feature::Glow));
    }

    #[test]
    fn a_path_that_names_the_data_folder_means_the_file_in_it() {
        let read = |path: &str| {
            let textures = vec![path.to_owned()];
            let part = ModelPart {
                textures,
                ..ModelPart::default()
            };
            Material::of(&part).textures.remove(0).path
        };
        for (path, expected) in [
            ("Data\\Textures\\Made\\Up.dds", "Textures\\Made\\Up.dds"),
            ("data/textures/up.dds", "textures/up.dds"),
            ("DATA\\/textures\\up.dds", "textures\\up.dds"),
            ("data\\textures\\data\\up.dds", "textures\\data\\up.dds"),
        ] {
            assert_eq!(read(path), expected);
        }
        // Everything else is handed on as it is.
        for path in [
            "textures\\data\\textures\\up.dds",
            "data\\data\\textures\\up.dds",
            "data\\up.dds",
            "database\\textures\\up.dds",
            "data\\textures.dds",
            "data",
            "dat\u{e9}\\textures\\up.dds",
        ] {
            assert_eq!(read(path), path);
        }
    }

    #[test]
    fn what_turns_with_the_camera_has_its_place_in_the_axes_of_the_engine() {
        let place = Transform {
            translation: [0.0, 0.0, 140.0],
            ..Transform::default()
        };
        let part = ModelPart {
            billboard: Some(Billboard {
                kind: BillboardKind::Node(1),
                place,
                part: Transform::default(),
            }),
            transform: place,
            ..ModelPart::default()
        };
        let material = Material::of(&part);
        let facing = material.facing.unwrap();
        assert_eq!(facing.turns, Some(Turns::AboutUp));
        assert_eq!(facing.place.transform_point3(Vec3::ZERO), Vec3::Y * 2.0);
        assert!(material.features().has(Feature::Facing));
    }

    #[test]
    fn an_unknown_flag_and_an_unknown_number_are_named() {
        let named = |material: Material| material.features().has(Feature::OtherShader);
        assert!(named(lit(&[ShaderFlag::new(9).unwrap()])));
        assert!(named(lit(&[ShaderFlag::new(63).unwrap()])));
        assert!(!named(lit(&[ShaderFlag::new(1).unwrap()])));
        let kind = ShaderKind::Lighting(Lighting::default());
        for number in [15, 77] {
            assert!(named(with(&[], kind, |surface| {
                surface.shader.as_mut().unwrap().number = number;
            })));
        }
    }

    #[test]
    fn a_feature_has_a_name_of_its_own_and_a_set_holds_them_all() {
        let names: std::collections::HashSet<_> =
            Feature::ALL.iter().map(|feature| feature.name()).collect();
        assert_eq!(names.len(), Feature::ALL.len());
        let all = Features::all();
        assert_eq!(all.iter().count(), Feature::ALL.len());
        let one: Features = [Feature::Glow].into_iter().collect();
        assert!(!all.without(one).has(Feature::Glow) && one.without(all).is_empty());
    }
}
