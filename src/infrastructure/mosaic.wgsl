// Each workgroup averages one disjoint tile of the current rectangle.
// Distribute the remainder across all tiles to avoid a thin revealing edge.
struct Area {
    origin: vec2<u32>,
    extent: vec2<u32>,
    stride: u32,
}

@group(0) @binding(0) var<storage, read_write> pixels: array<u32>;
@group(0) @binding(1) var<uniform> area: Area;
var<workgroup> totals: array<vec4<u32>, 64>;

@compute @workgroup_size(8, 8)
fn main(@builtin(workgroup_id) id: vec3<u32>,
        @builtin(num_workgroups) grid: vec3<u32>,
        @builtin(local_invocation_id) local: vec3<u32>,
        @builtin(local_invocation_index) i: u32) {
    let start = area.origin + id.xy * area.extent / grid.xy;
    let end = area.origin + (id.xy + vec2(1u)) * area.extent / grid.xy;
    var sum = vec4(0u);
    for (var y = start.y + local.y; y < end.y; y += 8u) {
        for (var x = start.x + local.x; x < end.x; x += 8u) {
            let p = pixels[y * area.stride + x];
            let a = p >> 24u;
            let rgb = vec3(p, p >> 8u, p >> 16u) & vec3(255u);
            sum += vec4(rgb * a, a);
        }
    }
    totals[i] = sum;
    storageBarrier();
    workgroupBarrier();
    for (var n = 32u; n > 0u; n /= 2u) {
        if (i < n) { totals[i] += totals[i + n]; }
        workgroupBarrier();
    }
    let total = totals[0];
    let count = (end.x - start.x) * (end.y - start.y);
    let rgb = total.xyz / max(total.w, 1u);
    let result = rgb.x | (rgb.y << 8u) | (rgb.z << 16u) | ((total.w / count) << 24u);
    for (var y = start.y + local.y; y < end.y; y += 8u) {
        for (var x = start.x + local.x; x < end.x; x += 8u) {
            pixels[y * area.stride + x] = result;
        }
    }
}
