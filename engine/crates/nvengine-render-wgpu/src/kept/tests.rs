// SPDX-License-Identifier: GPL-3.0-only

use bevy::app::TaskPoolPlugin;
use bevy::asset::{AssetApp, AssetPlugin};
use bevy::ecs::system::SystemParamFunction;
use bevy::ecs::world::FromWorld;
use bevy::pbr::PreprocessPipelines;
use bevy::shader::Shader;

use super::*;

/// What somebody has to do when Bevy's system is another one than the one for which this was written.
const READ_IT_AGAIN: &str = "Bevy's `prepare_preprocess_bind_groups` binds other things than it did. Read it with the functions \
                             that it calls. Whatever it takes a buffer, a size or a number from has to be in `Sources::list` or in \
                             `Sources::draws`, else the card draws with an old one. Then write here what it is now.";

/// The names of the types that a system asks for, without the words that every system has.
fn asks_for<M, F: SystemParamFunction<M>>(_: F) -> Vec<&'static str> {
    let all = std::any::type_name::<F::Param>();
    let names = all.split(|sign: char| !sign.is_alphanumeric() && sign != '_');
    let names = names.filter(|name| name.starts_with(char::is_uppercase));
    names
        .filter(|name| !["Commands", "Query", "Entity", "Res", "ResMut"].contains(name))
        .collect()
}

#[test]
fn bevy_binds_for_culling_what_it_did() {
    let asks = asks_for(prepare_preprocess_bind_groups);
    let known = [
        "ExtractedView",
        "ViewDepthPyramid",
        "PreviousViewUniformOffset",
        "RenderDevice",
        "PipelineCache",
        "BatchedInstanceBuffers",
        "MeshUniform",
        "MeshInputUniform",
        "IndirectParametersBuffers",
        "IndirectParametersBuildJobs",
        "SceneUnpackingBuffers",
        "MeshCullingDataBuffer",
        "RenderVisibilityRanges",
        "ViewUniforms",
        "PreviousViewUniforms",
        "PreprocessPipelines",
        "BinUnpackingBindGroups",
        "UniformAllocationBindGroups",
    ];
    assert_eq!(asks, known, "{READ_IT_AGAIN}");

    let mut app = App::new();
    app.add_plugins((TaskPoolPlugin::default(), AssetPlugin::default()))
        .init_asset::<Shader>();
    let pipelines = PreprocessPipelines::from_world(app.world_mut());
    let numbers = [
        &pipelines.direct_preprocess.bind_group_layout,
        &pipelines.gpu_frustum_culling_preprocess.bind_group_layout,
        &pipelines
            .gpu_frustum_culling_build_indexed_indirect_params
            .bind_group_layout,
        &pipelines
            .gpu_frustum_culling_build_non_indexed_indirect_params
            .bind_group_layout,
        &pipelines.bin_unpacking.bind_group_layout,
        &pipelines.uniform_allocation.local_scan.bind_group_layout,
    ]
    .map(|layout| {
        let numbers = layout.entries.iter().map(|entry| entry.binding);
        numbers.collect::<Vec<_>>()
    });
    let known: [&[u32]; 6] = [
        &[0, 3, 4, 5, 6],
        &[0, 3, 4, 5, 6, 7, 9, 10],
        &[0, 1, 3, 4, 5],
        &[0, 1, 3, 4, 5],
        &[0, 1, 2, 3, 4],
        &[0, 1, 2, 3],
    ];
    assert_eq!(numbers, known, "{READ_IT_AGAIN}");
}

#[test]
fn the_bindings_of_two_frames_take_turns() {
    let mut turns = Turns::default();
    let mut has = None;
    let mut made = Vec::new();
    // The frames by the number of their buffer. The third buffer comes instead of the second one.
    for buffer in [1, 2, 1, 2, 1, 3, 1, 3, 3] {
        turns.turn(has.take(), &mut vec![count("test", buffer)]);
        if turns.is_new {
            made.push(buffer);
        }
        let kept = turns.kept[turns.now].take();
        assert_eq!(kept.is_none(), turns.is_new);
        has = kept.or(Some(buffer));
        assert_eq!(has, Some(buffer));
    }
    assert_eq!(made, [1, 2, 3]);
}
