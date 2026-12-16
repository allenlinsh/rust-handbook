//! Taking the smaller count handles the last packet without a special case.

pub fn packet_sizes(mut bytes: u32, limit: u32) -> Vec<u32> {
    let mut sizes = Vec::new();
    if limit == 0 {
        return sizes;
    }
    while bytes > 0 {
        let size = bytes.min(limit);
        sizes.push(size);
        bytes -= size;
    }
    sizes
}
