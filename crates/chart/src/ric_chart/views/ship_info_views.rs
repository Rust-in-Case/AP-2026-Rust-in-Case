use contractors::shared::ShipId;
use contractors::views::{KeyedSource, ShipView};

type VecShipViews = Vec<(ShipId, Option<ShipView>)>;

/// The [`ShipView`] of each ship, as a [`KeyedSource`]
#[derive(Debug)]
pub struct ShipInfoViews {
    views: VecShipViews,
}

impl ShipInfoViews {
    /// Wraps `views` as is
    pub fn from(views: VecShipViews) -> Self {
        Self { views }
    }

    /// The wrapped views, in insertion order
    #[allow(unused)]
    pub fn views(&self) -> &VecShipViews {
        &self.views
    }
}

impl KeyedSource for ShipInfoViews {
    type Key = ShipId;
    type Value = Option<ShipView>;

    fn iter(&self) -> Box<dyn Iterator<Item = (Self::Key, &Self::Value)> + '_> {
        Box::new(self.views.iter().map(|(id, pos)| (*id, pos)))
    }

    fn get(&self, key: Self::Key) -> &Self::Value {
        self.views
            .iter()
            .find_map(|(id, view)| if *id == key { Some(view) } else { None })
            .unwrap_or(&None)
    }
}
