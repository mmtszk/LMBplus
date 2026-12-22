//! Keys of the graphics pipelines draws asked for in earlier runs of a
//! build, shipped so a first run keeps and warms them before its own cache
//! lists them. Only `make::key_of` digests: no shader or state bytes.

/// The drawn and quad mask variant pipeline keys of one build, one
/// 32-digit lowercase hex key per line.
#[derive(Debug, Clone, Copy)]
pub struct SeedPipelines {
    pub drawn: &'static str,
    pub quads: &'static str,
}

pub(crate) const XBOX_SERIES_MASTER: SeedPipelines = SeedPipelines {
    drawn: include_str!("seed_pipelines/drawn-b99f876b74d4a77f.txt"),
    quads: include_str!("seed_pipelines/quad-b99f876b74d4a77f.txt"),
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::KNOWN_BUILDS;

    fn keys(list: &str) -> Vec<&str> {
        assert!(list.ends_with('\n'), "a seed list ends with a line feed");
        list.lines().collect()
    }

    fn is_key(line: &str) -> bool {
        line.len() == 32 && line.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
    }

    #[test]
    fn every_seed_line_is_one_sorted_unique_32_digit_lowercase_hex_key() {
        for build in KNOWN_BUILDS {
            for list in [build.seed_pipelines.drawn, build.seed_pipelines.quads] {
                let keys = keys(list);
                assert!(!keys.is_empty(), "{}", build.label);
                assert!(keys.iter().all(|k| is_key(k)), "{}", build.label);
                assert!(keys.windows(2).all(|w| w[0] < w[1]), "{}", build.label);
            }
        }
    }

    #[test]
    fn the_master_build_seeds_its_frontier_draws_and_every_quad_was_drawn() {
        let drawn = keys(XBOX_SERIES_MASTER.drawn);
        let quads = keys(XBOX_SERIES_MASTER.quads);
        assert_eq!((drawn.len(), quads.len()), (2505, 283));
        for key in [
            "06ba65ad98f8c462e33f8f6006340679",
            "09c3197430bcd14e3e59ef15e27eafb3",
            "0ec4e1a2be9b91c835c91b0db306b37e",
            "155b8a8014d744a928c425626a74c31e",
            "22946a27a78c5d8607de6dab56b159d2",
            "2d64af57956ecf83557a630af52bd185",
            "46c6b6722b1ebb157d792d31e272e4af",
            "4bb21eb9697ec015b9fc869687f6324d",
            "4ce25d997e1b32796c6092eb471fcacc",
            "52612755527071cf913d65143cc28f76",
            "53923417d78fd58a5d27e6ddfe4bd13f",
            "63bba03925dbf6b2e52055dae43a890f",
            "64a0007c72a4a50af6fa6fe1ca9cc9e2",
            "668a65654f5d7dad63f92101a400b60d",
            "6fb86d86c18b58884dbe529ccab87096",
            "6fc80fb1e81b2879d5a93fe46aa1abb3",
            "7b3dc0e7016b37754c56fb44fd2b374a",
            "8f0f8ded4045544b7e9da631a2bcde4f",
            "98a0002611fa7fa3ec7b6aae59e5fa47",
            "9fc634c4ff103479921bd544f6e79dd3",
            "a0d2b47205839a45511dfbe2bafbebac",
            "b16c285cc7ffeea890acc7fb5287596f",
            "b30b805889c9407d14f6e715e0c10394",
            "d20e01d8357e8e82ce74a453243b32ef",
            "dfd3fdcdc1ea2a91a27169737139fb06",
            "ea51693becb621945afa2bd812168245",
            "f41709e97374bdfd311ffc7309cbf553",
            "fbbb9f9648fb2ddf38775e8a2a7ae3e9",
            "fe82fb68eae0270d80818df967132d79",
        ] {
            assert!(
                drawn.binary_search(&key).is_ok(),
                "missing startup PSO {key}"
            );
        }
        assert!(quads.iter().all(|q| drawn.binary_search(q).is_ok()));
        let master = KNOWN_BUILDS
            .iter()
            .find(|b| b.blake3.starts_with("b99f876b74d4a77f"));
        assert_eq!(
            master.map(|b| b.seed_pipelines.drawn),
            Some(XBOX_SERIES_MASTER.drawn)
        );
    }
}
