use syncthing_core::DeviceId;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PeerSet {
    peers: Vec<DeviceId>,
}

pub type InitialSyncPeers = PeerSet;

pub type ConnectedPeers = PeerSet;

impl PeerSet {
    pub fn begin(&mut self, peer: DeviceId) {
        if !self.peers.contains(&peer) {
            self.peers.push(peer);
        }
    }

    pub fn end(&mut self, peer: DeviceId) {
        self.peers.retain(|p| *p != peer);
    }

    pub fn clear(&mut self) {
        self.peers.clear();
    }

    pub fn is_active(&self) -> bool {
        !self.peers.is_empty()
    }
}
