/// Something the host publishes as a result of a tick, an event, or a swing.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum Event {
    /// A moving actor's new velocity, sent to game-core.
    Velocity {
        /// The actor's game-core entity id.
        entity_id: u32,
        /// Pixels per second to the right.
        vx: f32,
        /// Pixels per second down.
        vy: f32,
    },
    /// An actor changed state: `idle`, `walk`, `attack`, `hurt`, `death`, or `gone`.
    State {
        /// The actor's game-core entity id.
        entity_id: u32,
        /// The state it is in now.
        state: &'static str,
    },
    /// A behaviour asks for the sprite of a state of its own naming.
    Animation {
        /// The actor's game-core entity id.
        entity_id: u32,
        /// The state whose sprite to show.
        state: String,
    },
    /// An actor's attack landed on the target.
    Damage {
        /// Who was hit.
        target: u32,
        /// Health taken.
        amount: u8,
        /// Where the attack came from.
        source: (f32, f32),
    },
    /// A swing struck an actor.
    Hit {
        /// The number of the swing.
        sequence: u32,
        /// Who was struck.
        entity_id: u32,
        /// Where they stood.
        at: (f32, f32),
    },
    /// An actor fired a projectile; the host moves it from here on.
    Projectile {
        /// The id its later events carry.
        id: u32,
        /// The actor that fired it.
        owner: u32,
        /// Where it starts.
        at: (f32, f32),
        /// Pixels per second.
        velocity: (f32, f32),
        /// What the game draws it as.
        kind: String,
        /// Seconds it flies before it ends.
        life: f32,
        /// How close it must come to hit.
        radius: f32,
        /// Health it takes.
        damage: u8,
    },
    /// A projectile hit something, ran out of time, or struck a wall.
    ProjectileEnd {
        /// The id its `Projectile` event gave it.
        id: u32,
        /// Where it ended.
        at: (f32, f32),
    },
    /// An actor lost its last health; `rewards` is a JSON object of counts.
    Defeated {
        /// The actor's game-core entity id.
        entity_id: u32,
        /// Where it fell.
        at: (f32, f32),
        /// What the player gains.
        rewards: String,
    },
    /// A named game event; entity `0` is none.
    Named {
        /// The name the game or a behaviour chose for it.
        name: String,
        /// The entity it is about.
        entity: u32,
        /// What the event carries.
        data: serde_json::Value,
    },
    /// A message a behaviour sends.
    Command {
        /// The bus topic it goes out on.
        topic: &'static str,
        /// The encoded message.
        payload: Vec<u8>,
    },
}
