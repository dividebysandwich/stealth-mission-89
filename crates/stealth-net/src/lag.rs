//! Test aid: a slow line. [`Lag`] passes a client's datagrams on late, unevenly and not all of
//! them, both ways, as a far server's line does (`--net-lag ms[,jitter ms[,loss %]]`: each way).

use std::collections::VecDeque;
use std::net::SocketAddr;
use std::time::Duration;

use web_time::Instant;

use crate::transport::Datagrams;

type Queue = VecDeque<(Instant, Vec<u8>, SocketAddr)>;

pub struct Lag {
    line: Box<dyn Datagrams>,
    way: f32,
    jitter: f32,
    loss: f32,
    rng: u32,
    out: Queue,
    back: Queue,
}

impl Lag {
    /// `line`, as slow as `--net-lag` says (as it is without).
    pub fn from_args(line: Box<dyn Datagrams>) -> Box<dyn Datagrams> {
        let arg = std::env::args().skip_while(|a| a != "--net-lag").nth(1);
        let Some(arg) = arg else { return line };
        let v: Vec<f32> = arg.split(',').filter_map(|v| v.parse().ok()).collect();
        let at = |k: usize| v.get(k).copied().unwrap_or(0.0).max(0.0);
        Box::new(Self::new(line, at(0), at(1), at(2) / 100.0))
    }

    /// Each datagram takes `way` ms and up to `jitter` ms more; a share `loss` never arrives.
    pub fn new(line: Box<dyn Datagrams>, way: f32, jitter: f32, loss: f32) -> Self {
        Self { line, way, jitter, loss, rng: 0x9E37_79B9, out: Queue::new(), back: Queue::new() }
    }

    fn random(&mut self) -> f32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 17;
        self.rng ^= self.rng << 5;
        (self.rng % 10_000) as f32 / 10_000.0
    }

    /// When a datagram sent now arrives; None: never.
    fn arrival(&mut self) -> Option<Instant> {
        let lost = self.random() < self.loss;
        let ms = self.way + self.jitter * self.random();
        (!lost).then(|| Instant::now() + Duration::from_secs_f32(ms / 1000.0))
    }

    /// Sends what has been on its way long enough.
    fn deliver(&mut self) {
        let now = Instant::now();
        while let Some((_, p, to)) = self.out.pop_front_if(|(at, ..)| *at <= now) {
            self.line.send_to(&p, to);
        }
    }
}

impl Datagrams for Lag {
    fn recv_from(&mut self, buf: &mut [u8]) -> std::io::Result<(usize, SocketAddr)> {
        self.deliver();
        while let Ok((n, from)) = self.line.recv_from(buf) {
            if let Some(at) = self.arrival() {
                self.back.push_back((at, buf[..n].to_vec(), from));
            }
        }
        let now = Instant::now();
        let Some((_, p, from)) = self.back.pop_front_if(|(at, ..)| *at <= now) else {
            return Err(std::io::ErrorKind::WouldBlock.into());
        };
        let n = p.len().min(buf.len());
        buf[..n].copy_from_slice(&p[..n]);
        Ok((n, from))
    }

    fn send_to(&mut self, p: &[u8], to: SocketAddr) {
        self.deliver();
        if let Some(at) = self.arrival() {
            self.out.push_back((at, p.to_vec(), to));
        }
    }

    fn local_addr(&self) -> Option<SocketAddr> {
        self.line.local_addr()
    }

    fn closed(&self) -> Option<String> {
        self.line.closed()
    }
}
