use std::fmt;

use smithay::input::touch::{
    DownEvent, MotionEvent, OrientationEvent, ShapeEvent, TouchGrab, GrabStartData,
    TouchInnerHandle, UpEvent,
};
use smithay::input::SeatHandler;
use smithay::utils::{Logical, Point};

// TouchDownGrab from Smithay, but provided by niri itself through
// SeatHandler::touch_down_grab instead of the stock default.
//
// Behaviour is identical: the grab keeps the touch focused on the surface it
// landed on until all fingers lift. Owning the type lets the gesture stack
// recognise "the compositor's own implicit grab" by downcast without
// reaching into Smithay's grab types, and gives it a place to carry state
// later.
pub struct TouchDownGrab<D: SeatHandler> {
    /// Start data for this grab
    pub start_data: GrabStartData<D>,
    /// Currently active touch points
    pub touch_points: usize,
}

impl<D: SeatHandler> TouchDownGrab<D> {
    pub fn new(start_data: GrabStartData<D>) -> Self {
        Self {
            start_data,
            touch_points: 1,
        }
    }
}

impl<D: SeatHandler + 'static> fmt::Debug for TouchDownGrab<D> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TouchDownGrab")
            .field("start_data", &self.start_data)
            .field("touch_points", &self.touch_points)
            .finish()
    }
}

impl<D: SeatHandler + 'static> TouchGrab<D> for TouchDownGrab<D> {
    fn down(
        &mut self,
        data: &mut D,
        handle: &mut TouchInnerHandle<'_, D>,
        _focus: Option<(<D as SeatHandler>::TouchFocus, Point<f64, Logical>)>,
        event: &DownEvent,
    ) {
        handle.down(data, self.start_data.focus.clone(), event);
        self.touch_points += 1;
    }

    fn up(&mut self, data: &mut D, handle: &mut TouchInnerHandle<'_, D>, event: &UpEvent) {
        handle.up(data, event);
        self.touch_points = self.touch_points.saturating_sub(1);
        if self.touch_points == 0 {
            handle.unset_grab(self, data);
        }
    }

    fn motion(
        &mut self,
        data: &mut D,
        handle: &mut TouchInnerHandle<'_, D>,
        _focus: Option<(<D as SeatHandler>::TouchFocus, Point<f64, Logical>)>,
        event: &MotionEvent,
    ) {
        handle.motion(data, self.start_data.focus.clone(), event)
    }

    fn frame(&mut self, data: &mut D, handle: &mut TouchInnerHandle<'_, D>) {
        handle.frame(data)
    }

    fn cancel(&mut self, data: &mut D, handle: &mut TouchInnerHandle<'_, D>) {
        handle.cancel(data);
        handle.unset_grab(self, data);
    }

    fn shape(&mut self, data: &mut D, handle: &mut TouchInnerHandle<'_, D>, event: &ShapeEvent) {
        handle.shape(data, event)
    }

    fn orientation(
        &mut self,
        data: &mut D,
        handle: &mut TouchInnerHandle<'_, D>,
        event: &OrientationEvent,
    ) {
        handle.orientation(data, event)
    }

    fn start_data(&self) -> &GrabStartData<D> {
        &self.start_data
    }

    fn unset(&mut self, _data: &mut D) {}
}
