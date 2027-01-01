use bevy::prelude::*;

use startup::{Session, YardSystems};

mod aside;
mod audio;
mod canopy;
mod character;
mod custom_world;
#[cfg(not(target_arch = "wasm32"))]
mod desktop_settings;
#[cfg(target_os = "windows")]
mod dx12;
mod farm;
mod football;
mod grade;
mod grain;
mod heavens;
mod mipmaps;
#[cfg(not(target_arch = "wasm32"))]
mod native_bench;
#[cfg(not(target_arch = "wasm32"))]
mod native_tour;
mod optics;
mod perf;
mod quality;
mod resolution;
mod shade;
mod shafts;
mod startup;
mod still;
mod surface;
mod visual;
mod weather;
mod weld;
mod world;

fn main() {
    #[cfg(target_arch = "wasm32")]
    startup::mark("orchard:rust-main");
    let plugins = DefaultPlugins;
    #[cfg(target_os = "windows")]
    let plugins = plugins.set(dx12::renderer());
    // The web bundle contains no .meta files. Avoid a failed request per asset.
    #[cfg(target_arch = "wasm32")]
    let plugins = plugins.set(AssetPlugin {
        meta_check: bevy::asset::AssetMetaCheck::Never,
        ..default()
    });
    let mut app = App::new();
    app.add_plugins(plugins.set(WindowPlugin {
        primary_window: Some(Window {
            title: "Blaze Valley".into(),
            resolution: (1080, 720).into(),
            #[cfg(target_arch = "wasm32")]
            canvas: Some("#yard".into()),
            #[cfg(target_arch = "wasm32")]
            fit_canvas_to_parent: true,
            #[cfg(target_arch = "wasm32")]
            prevent_default_event_handling: false,
            ..default()
        }),
        ..default()
    }))
    .add_plugins((
        audio::GameAudio,
        MaterialPlugin::<farm::Water>::default(),
        MaterialPlugin::<grain::Painted>::default(),
        MaterialPlugin::<character::fill::Filled>::default(),
        MaterialPlugin::<world::Meadow>::default(),
        MaterialPlugin::<world::SnowCover>::default(),
        MaterialPlugin::<world::Fire>::default(),
        MaterialPlugin::<farm::YardWater>::default(),
        MaterialPlugin::<farm::Tank>::default(),
    ))
    .add_plugins((
        startup::Opening,
        football::Football,
        farm::Undersea,
        weather::Skies,
        grade::GradePlugin,
        optics::OpticsPlugin,
        shade::ShadePlugin,
    ))
    .add_systems(PreStartup, surface::lay)
    .add_observer(character::join::arrive)
    .add_observer(canopy::grow)
    .add_systems(
        PostUpdate,
        (grain::paint, mipmaps::mipmap, character::fill::fill),
    )
    .add_systems(Update, perf::monitor)
    .add_systems(Update, resolution::sharpen)
    .add_systems(
        PostUpdate,
        grain::see_through
            .in_set(YardSystems)
            .after(grain::paint)
            .after(TransformSystems::Propagate),
    )
    .add_systems(
        PostUpdate,
        (farm::identify_finishes, farm::paint_boat)
            .chain()
            .in_set(YardSystems),
    )
    .add_systems(
        PostUpdate,
        (farm::pour_water, farm::animate_decor)
            .before(grain::paint)
            .before(TransformSystems::Propagate)
            .in_set(YardSystems),
    )
    .add_systems(
        PostUpdate,
        (farm::identify_nursery, farm::dress_nursery)
            .chain()
            .before(grain::paint)
            .in_set(YardSystems),
    )
    // In the frame a rig appears, or every tool it carries shows at once.
    .add_systems(
        PostUpdate,
        farm::equip_tools
            .before(bevy::camera::visibility::VisibilitySystems::VisibilityPropagate)
            .in_set(YardSystems),
    )
    .add_systems(
        PostUpdate,
        character::dress
            .before(bevy::camera::visibility::VisibilitySystems::VisibilityPropagate)
            .in_set(YardSystems),
    )
    .init_resource::<character::look::Fitting>()
    .init_resource::<character::join::Finishes>()
    .init_resource::<world::Sown>()
    // Last, so a rack is never taken away from under a system that is still setting it up.
    .add_systems(
        Last,
        character::look::order
            .run_if(in_state(Session::Yard).or_else(in_state(Session::Character))),
    )
    .add_systems(
        PostUpdate,
        (character::look::fit, character::join::farmer)
            .chain()
            .after(character::dress)
            .before(bevy::camera::visibility::VisibilitySystems::VisibilityPropagate)
            .run_if(in_state(Session::Yard).or_else(in_state(Session::Character))),
    )
    .add_systems(
        PostUpdate,
        (character::look::shape, character::look::hold_shape)
            .chain()
            .after(bevy::app::AnimationSystems)
            .before(bevy::transform::TransformSystems::Propagate),
    )
    .add_systems(
        PostUpdate,
        character::villagers::gaze
            .after(bevy::app::AnimationSystems)
            .before(bevy::transform::TransformSystems::Propagate)
            .in_set(YardSystems)
            .run_if(not(quality::low)),
    )
    .add_plugins(character::creator::Creator)
    // On the farm and on the pitch alike.
    .add_systems(
        PostUpdate,
        (character::villagers::dress, character::join::villagers)
            .chain()
            .before(bevy::camera::visibility::VisibilitySystems::VisibilityPropagate),
    )
    .add_systems(
        Update,
        (
            character::villagers::idle,
            character::villagers::settle.run_if(quality::low),
            character::villagers::doze.run_if(not(quality::low)),
            (
                character::villagers::stroll.run_if(not(quality::low)),
                character::villagers::greet,
                character::villagers::transfer,
                character::villagers::step,
            )
                .chain(),
            character::villagers::grow,
            character::villagers::ink_throws_no_shadow,
        )
            .in_set(YardSystems),
    )
    .init_resource::<farm::signs::Editor>()
    .add_systems(
        Update,
        farm::signs::edit
            .before(character::move_player)
            .in_set(YardSystems)
            .run_if(startup::playing),
    )
    .add_systems(
        Update,
        farm::signs::paint
            .after(farm::display_shop)
            .after(farm::show_yard)
            .in_set(YardSystems),
    )
    .add_systems(
        Update,
        farm::solar_lights
            .after(farm::show_yard)
            .in_set(YardSystems),
    )
    .add_systems(
        Update,
        farm::show_cup.after(farm::show_yard).in_set(YardSystems),
    )
    .init_resource::<world::Daylight>()
    .add_systems(
        Update,
        farm::solar_tick
            .after(world::hour)
            .before(farm::fixtures)
            .before(farm::preview_build)
            .before(farm::show_yard)
            .in_set(YardSystems),
    )
    .init_resource::<farm::Ripples>()
    .init_resource::<farm::Burst>()
    .init_resource::<farm::Shake>()
    .init_resource::<world::Snowpack>()
    .add_systems(
        Update,
        farm::cheat
            .after(farm::interact)
            .before(farm::autosave)
            .in_set(YardSystems),
    )
    .add_systems(
        Update,
        (
            farm::sprinklers,
            farm::wander_hens,
            farm::fixtures,
            farm::preview_build,
            farm::show_houses,
            farm::show_pipes,
            farm::water_tower,
            farm::sync_soil,
            farm::show_plots,
        )
            .after(farm::interact)
            .in_set(YardSystems),
    )
    .add_systems(
        Update,
        (farm::covers, world::wildlife, world::hop)
            .after(farm::interact)
            .in_set(YardSystems),
    )
    .add_systems(
        Update,
        (
            farm::furnish,
            farm::cut_floor,
            farm::glimmer.after(world::hour),
            farm::stock_tanks,
            farm::show_yard,
            farm::show_greenhouses,
            farm::choose,
        )
            .chain()
            .after(farm::interact)
            .in_set(YardSystems),
    )
    .add_systems(
        Update,
        (farm::select_bed, farm::point)
            .after(farm::interact)
            .in_set(YardSystems),
    )
    .add_systems(
        OnEnter(Session::Yard),
        (
            world::spawn,
            character::spawn,
            character::villagers::spawn,
            farm::spawn,
            farm::spawn_markers,
            farm::prepare,
            shafts::prepare,
            farm::prepare_smoke,
            farm::build_lounge,
            farm::stock_pond,
            football::court::spawn,
        )
            .run_if(aside::first_visit),
    )
    .add_systems(
        Update,
        (
            character::move_player.run_if(farm::signs::playing.and_then(startup::playing)),
            farm::interact.run_if(farm::signs::playing.and_then(startup::playing)),
            farm::autosave.run_if(startup::can_autosave),
            character::pose,
            character::animate,
            farm::present,
            farm::display_shop,
            farm::grow,
            (farm::show_tools, farm::joint::fit, farm::joint::burn),
            farm::stream,
            farm::announce,
            farm::burst,
            farm::collect,
            farm::ripen,
            (
                farm::drift,
                farm::ambient,
                canopy::season,
                (farm::mark_windows, shafts::update).chain(),
                farm::pop,
            )
                .chain(),
            farm::contact_shadow,
            world::follow_player,
            world::fit_shadows,
            world::hide_land,
        )
            .chain()
            .in_set(YardSystems),
    )
    .add_systems(
        Update,
        farm::hold_up.after(character::animate).in_set(YardSystems),
    )
    .add_systems(
        Update,
        (farm::serve, farm::kick_off)
            .after(farm::interact)
            .in_set(YardSystems),
    )
    // Once the hand has moved, so the rod never trails it by a frame.
    .add_systems(
        PostUpdate,
        (
            character::strike_pose,
            (character::ride::identify, character::ride::spin).chain(),
        )
            .after(bevy::app::AnimationSystems)
            .before(bevy::transform::TransformSystems::Propagate)
            .in_set(YardSystems),
    )
    .add_systems(
        Update,
        world::string_lights
            .after(farm::interact)
            .in_set(YardSystems),
    )
    .add_systems(
        PostUpdate,
        farm::cookware
            .after(bevy::transform::TransformSystems::Propagate)
            .in_set(YardSystems),
    )
    .add_systems(
        PostUpdate,
        (farm::angle, farm::follow_farmer)
            .chain()
            .after(bevy::transform::TransformSystems::Propagate)
            .in_set(YardSystems),
    )
    .add_systems(
        Update,
        (
            (world::rustle, world::flutter_tips).chain(),
            world::hour,
            (world::street_lamps, world::fire_pits, world::fill),
            farm::float,
            (
                farm::ride_deck,
                farm::identify_enamel,
                farm::paint_bike,
                farm::show_bike,
            ),
            farm::select_boat,
            (
                farm::identify_rigging,
                farm::trim_sails,
                farm::rig_cloth,
                farm::billow,
                farm::untie,
                farm::tide,
                farm::shorefill,
            )
                .chain(),
            farm::decorate_boat,
            (farm::build_nursery, farm::build_terrace),
            farm::place_buildings,
            (world::reshape_ground, world::seasons),
            world::flutter,
            farm::topple,
            farm::bow_spray,
            (farm::exhale, farm::chimney_smoke),
            farm::waft,
            farm::fill_chambers,
            (farm::splash, farm::ripple),
            farm::beckon,
            character::show_farmer,
        )
            .after(farm::burst)
            .in_set(YardSystems),
    );
    app.add_systems(
        OnEnter(Session::Yard),
        custom_world::spawn
            .after(farm::spawn)
            .run_if(resource_exists::<custom_world::Custom>.and_then(aside::first_visit)),
    )
    .add_systems(
        Update,
        (
            custom_world::arrive,
            custom_world::stand
                .after(character::move_player)
                .before(world::follow_player),
        )
            .in_set(YardSystems)
            .run_if(resource_exists::<custom_world::Custom>),
    );
    app.add_observer(weld::weld);
    if quality::low() {
        app.init_resource::<still::Stills>()
            .add_observer(still::learn)
            .add_systems(PostUpdate, still::join.before(grain::paint));
    }
    app.add_systems(
        PostUpdate,
        visual::heighten.before(bevy::transform::TransformSystems::Propagate),
    );
    app.add_systems(
        Update,
        (
            farm::strike.after(farm::interact).before(farm::burst),
            (
                farm::damage_numbers,
                farm::shudder,
                farm::rim.after(farm::choose),
            )
                .after(farm::strike),
        )
            .in_set(YardSystems),
    );
    app.add_systems(
        Update,
        farm::assemble
            .after(farm::fixtures)
            .after(farm::show_yard)
            .in_set(YardSystems),
    )
    .add_systems(
        PostUpdate,
        farm::tint_ghosts.before(grain::paint).in_set(YardSystems),
    );
    app.add_systems(
        Update,
        farm::come_down.after(farm::interact).in_set(YardSystems),
    );
    app.add_systems(Update, farm::swim.in_set(YardSystems));
    app.add_systems(
        Update,
        (
            world::tend,
            world::refine.run_if(|| !quality::low()),
            world::stir,
            world::snow,
            world::kick_up,
            world::wear_off,
        )
            .after(farm::burst)
            .in_set(YardSystems),
    );
    app.add_systems(
        Update,
        (farm::sniff, farm::sprout)
            .after(farm::interact)
            .in_set(YardSystems),
    );
    #[cfg(target_arch = "wasm32")]
    app.add_systems(
        Update,
        (
            farm::fish_hud,
            farm::wild_hud,
            farm::kitchen_hud,
            farm::angler_hud,
        )
            .after(farm::interact)
            .in_set(YardSystems),
    );
    #[cfg(target_arch = "wasm32")]
    startup::mark("orchard:bevy-run");
    #[cfg(target_arch = "wasm32")]
    app.add_systems(Update, resolution::apply);
    #[cfg(not(target_arch = "wasm32"))]
    app.add_systems(
        PostUpdate,
        resolution::apply.before(bevy::ui::UiSystems::Prepare),
    );
    #[cfg(not(target_arch = "wasm32"))]
    desktop_settings::install(&mut app);
    #[cfg(not(target_arch = "wasm32"))]
    native_bench::install(&mut app);
    #[cfg(not(target_arch = "wasm32"))]
    native_tour::install(&mut app);
    #[cfg(not(target_arch = "wasm32"))]
    farm::town_desk::install(&mut app);
    #[cfg(not(target_arch = "wasm32"))]
    app.init_resource::<perf::Shown>();
    #[cfg(not(target_arch = "wasm32"))]
    farm::hud::install(&mut app);
    app.run();
}
