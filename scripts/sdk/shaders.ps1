param([int]$Jobs = 8)
# As in mpv ci/build-win32.ps1, resolve this at configure time. No installs.
$file = 'shaderc/third_party/CMakeLists.txt'
$source = Get-Content -Raw $file
$source = $source.Replace('set(GLSLANG_ENABLE_INSTALL $<NOT:${SKIP_GLSLANG_INSTALL}>)','set(GLSLANG_ENABLE_INSTALL OFF)')
Set-Content $file -Value $source -NoNewline
$common = @('-G','Ninja','-DCMAKE_BUILD_TYPE=Release','-DCMAKE_C_COMPILER=clang-cl',
    '-DCMAKE_CXX_COMPILER=clang-cl','-DCMAKE_MSVC_RUNTIME_LIBRARY=MultiThreaded',
    '-DCMAKE_POLICY_DEFAULT_CMP0091=NEW','-DCMAKE_EXPORT_COMPILE_COMMANDS=ON',
    '-DFETCHCONTENT_FULLY_DISCONNECTED=ON')
cmake -S shaderc -B sc @common -DSHADERC_ENABLE_SHARED_CRT=OFF -DSHADERC_SKIP_INSTALL=ON -DSHADERC_SKIP_TESTS=ON -DSHADERC_SKIP_EXAMPLES=ON -DSHADERC_SKIP_COPYRIGHT_CHECK=ON
if ($LASTEXITCODE) { throw 'Shaderc configuration failed' }
cmake -S spirv-cross -B cross @common -DSPIRV_CROSS_CLI=OFF -DSPIRV_CROSS_ENABLE_TESTS=OFF -DSPIRV_CROSS_ENABLE_MSL=OFF -DSPIRV_CROSS_ENABLE_CPP=OFF -DSPIRV_CROSS_ENABLE_REFLECT=OFF -DSPIRV_CROSS_EXCEPTIONS_TO_ASSERTIONS=ON
if ($LASTEXITCODE) { throw 'SPIRV-Cross configuration failed' }
ninja -C sc -j $Jobs -v shaderc_combined
if ($LASTEXITCODE) { throw 'Shaderc failed' }
ninja -C cross -j $Jobs -v spirv-cross-c
if ($LASTEXITCODE) { throw 'SPIRV-Cross failed' }
