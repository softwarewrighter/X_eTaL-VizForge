Detail and surroundings. Textures as functions of position or UV evaluated over batches: noise, checker, brick, wood, marble, scratches, woven cloth; image textures (sRGB and linear) with filtering; mapping by UV, box and world; driving any material input, bumps, normal maps and true displacement.
Bake procedural textures to images for GLB export, 8 and 16 bit.
Environments: a physical sky by sun position and haze, HDR images sampled by brightness, a studio of soft boxes and cards; ground that catches shadows; an environment may light without being seen.
Tests: importance sampling agrees with uniform sampling, a rotated environment equals a rotated scene, texture filtering does not shimmer over a camera move, CPU and GPU agree.
Example: the vase in wood and marble; the castle at sunset.