use bevy::{core_pipeline::tonemapping::Tonemapping, prelude::*};
use bevy_gaussian_splatting::{
    CloudSettings, GaussianCamera, GaussianSplattingPlugin, PlanarGaussian3dHandle,
};
use bevy_mod_openxr::{
    add_xr_plugins, reference_space::OxrReferenceSpacePlugin, resources::OxrSessionConfig,
    types::EnvironmentBlendMode,
};
use bevy_mod_xr::hand_debug_gizmos::HandGizmosPlugin;
use openxr::ReferenceSpaceType;

fn main() -> AppExit {
    App::new()
        .add_plugins(add_xr_plugins(DefaultPlugins).set(OxrReferenceSpacePlugin {
            default_primary_ref_space: ReferenceSpaceType::LOCAL,
        }))
        .insert_resource(OxrSessionConfig {
            blend_mode_preference: vec![
                EnvironmentBlendMode::ALPHA_BLEND,
                EnvironmentBlendMode::ADDITIVE,
                EnvironmentBlendMode::OPAQUE,
            ],
            ..Default::default()
        })
        .add_plugins(HandGizmosPlugin)
        .add_plugins(GaussianSplattingPlugin)
        .insert_resource(ClearColor(Color::NONE))
        .add_systems(Startup, setup)
        .add_systems(PreUpdate, mod_cams)
        .run()
}

fn setup(mut cmds: Commands, server: Res<AssetServer>) {
    cmds.spawn((
        PlanarGaussian3dHandle(server.load("gsplat.ply")),
        Transform::from_scale(Vec3::splat(0.01)),
        CloudSettings::default(),
    ));
     cmds.spawn((
        Camera3d::default(),
        Transform::from_translation(Vec3::new(0.0, 1.5, 5.0)),
        Tonemapping::None,
        GaussianCamera::default(),
    ));
}
fn mod_cams(query: Query<Entity, (With<Camera3d>, Without<GaussianCamera>)>, mut cmds: Commands) {
    for e in query {
        cmds.entity(e)
            .insert(Tonemapping::None)
            .insert(GaussianCamera { warmup: true });
    }
}
