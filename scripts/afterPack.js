const fs = require('node:fs');
const path = require('node:path');

/**
 * electron-builder afterPack hook that strips unused GPU/WebGPU/Vulkan shader compilers
 * (~35 MB uncompressed) since GeoShield runs with app.disableHardwareAcceleration()
 * and uses zero WebGL/WebGPU/3D rendering.
 */
exports.default = async function afterPack(context) {
  const appOutDir = context.appOutDir;
  const removableFiles = [
    'dxcompiler.dll',
    'dxil.dll',
    'vk_swiftshader.dll',
    'vk_swiftshader_icd.json',
    'vulkan-1.dll',
    'd3dcompiler_47.dll'
  ];

  let savedBytes = 0;
  for (const file of removableFiles) {
    const fullPath = path.join(appOutDir, file);
    if (fs.existsSync(fullPath)) {
      const stat = fs.statSync(fullPath);
      fs.unlinkSync(fullPath);
      savedBytes += stat.size;
    }
  }

  // Keep only en-US locale pack
  const localesDir = path.join(appOutDir, 'locales');
  if (fs.existsSync(localesDir)) {
    for (const entry of fs.readdirSync(localesDir)) {
      if (entry.toLowerCase() !== 'en-us.pak') {
        const p = path.join(localesDir, entry);
        savedBytes += fs.statSync(p).size;
        fs.unlinkSync(p);
      }
    }
  }

  console.log(
    `  • afterPack slimming: removed ${(savedBytes / (1024 * 1024)).toFixed(1)} MB of unused GPU/locale files`
  );
};
