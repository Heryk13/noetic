# Noetic

Open-source editor and runtime, written in Rust + Bevy, for game animals that feel alive: they have needs and personalities, perceive the world with limited senses, react to danger, live in groups, mark territory, fight and follow a day/night routine.

Behavior is built and tested in a 2D editor, exported to a `.noetic.ron` file and loaded by the game through the `noetic` crate.

> Status: milestone M8 (Ecosystem) is done. The editor shows a species' brain as a graph
> to edit (connect blocks, set chances, reactions, activities and their steps) and a World map
> to test it in (time controls, test player, food, terrain editing), each animal's page
> (personality against its species, presets, quirks, what it learned) with a reaction test that
> runs the real brain on isolated copies, with undo, saves the project as it goes, and exports
> or imports the `.noetic.ron`. A Bevy game adds `NoeticPlugin`, loads
> that file and its animals graze, drink, rest and flee from the player. They see less at
> night and into tall grass, hear footsteps and noises, smell with the wind, grow used to a
> player who keeps still and fear more where they took fright before. Pain frightens them, a
> hurt animal limps and heals with time, and one with no health left dies; they leave scent
> marks around their shelter, and calm down faster by their own safe ones. Four species are
> built in: the rabbit, alone, which thumps to warn the others; the deer, a herd that follows
> its leader, raises its tail in alarm and flees together; the bird, a flock that flies, perches
> in the trees, sings in the morning and evening, and chirps to every species before it takes
> off; and the boar, a band that roots for food, wallows in mud, charges or flees when
> threatened, and fights its own kind.

## Using it in a game

```rust
use bevy::prelude::*;
use noetic::prelude::*;

fn main() {
    App::new()
        .add_plugins((DefaultPlugins, NoeticPlugin))
        .add_systems(Startup, spawn)
        .run();
}

fn spawn(mut commands: Commands, assets: Res<AssetServer>) {
    commands.spawn((Food { radius: 6.0 }, Transform::from_xyz(10.0, 0.0, 0.0)));
    commands.spawn((NoeticPlayer::default(), Transform::default()));
    commands.spawn(NoeticAgent {
        species: assets.load("rabbit.noetic.ron"),
        ..default()
    });
}
```

Noetic only thinks: every fixed step it writes a `MoveIntent` (target, gait, speed) on each
animal, and the game moves the `Transform` with its own navigation. Insert `MoveFailed` when
the target cannot be reached. Mark the places animals look for with `Food`, `WaterSource`,
`Burrow`, `Bush`, `Tree`, `Mud` and `Cover`. The ground is the XZ plane; a 2D game inserts
`NoeticConfig { ground: Ground::Xy, ..default() }` before the plugin.

## Development

- `just check`: formatting, clippy and every test
- `just fix`: apply clippy fixes and format the code
- `just test`: the tests only
- `cargo run -p noetic --example rabbit_in_game`: the rabbit in a meadow, with a player you
  walk with WASD or the arrow keys
- `cargo run -p noetic_editor`: the editor, on the built-in rabbit
- `cargo run -p noetic_editor --features dev`: the editor with its dev tools;
  `NOETIC_AREA=world` or `individuals` opens it on that area and `NOETIC_SCREENSHOT=<file.png>` saves a
  picture of the window and quits

## Documentation

Everything is in [docs/](docs/README.md): vision, requirements definition, basic design, external design, internal design, detailed design and the clickable prototype.

## License

Licensed under either of [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.
