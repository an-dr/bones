wire_message!(
    /// A viewport onto the world: the scene drawn again, clipped to a
    /// rectangle of the window with a camera of its own. View `0` is the
    /// main one, whose camera is `gfx/set-camera` and whose rectangle this
    /// replaces. A zero width removes a view.
    SetView, "gfx/set-view",
    {
        /// The view.
        view: u8,
        /// Left edge, in the fixed logical coordinates draws use.
        x: u32,
        /// Top edge.
        y: u32,
        /// Width; `0` removes the view.
        w: u32,
        /// Height.
        h: u32,
        /// World x at the view's left edge; ignored for view `0`.
        camera_x: f32,
        /// World y at the view's top edge.
        camera_y: f32,
        /// The view's zoom.
        zoom: f32,
    }
);
