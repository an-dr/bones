/// Something the host publishes as a result of a tick, an event, or a swing.
#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    /// A moving actor's new velocity, sent to game-core.
    Velocity { entity_id: u32, vx: f32, vy: f32 },
    /// An actor changed state: `idle`, `walk`, `attack`, `hurt`, `death`, or `gone`.
    State { entity_id: u32, state: &'static str },
    /// A behaviour asks for the sprite of a state of its own naming.
    Animation { entity_id: u32, state: String },
    /// An actor's attack landed on the target.
    Damage {
        target: u32,
        amount: u8,
        source: (f32, f32),
    },
    /// A swing struck an actor.
    Hit {
        sequence: u32,
        entity_id: u32,
        at: (f32, f32),
    },
    /// An actor fired a projectile; the host moves it from here on.
    Projectile {
        id: u32,
        owner: u32,
        at: (f32, f32),
        velocity: (f32, f32),
        kind: String,
        life: f32,
        radius: f32,
        damage: u8,
    },
    /// A projectile hit something, ran out of time, or struck a wall.
    ProjectileEnd { id: u32, at: (f32, f32) },
    /// An actor lost its last health; `rewards` is a JSON object of counts.
    Defeated {
        entity_id: u32,
        at: (f32, f32),
        rewards: String,
    },
    /// A named game event; entity `0` is none.
    Named {
        name: String,
        entity: u32,
        data: serde_json::Value,
    },
    /// A message a behaviour sends.
    Command {
        topic: &'static str,
        payload: Vec<u8>,
    },
}
