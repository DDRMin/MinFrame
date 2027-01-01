"""Local Meson integration for the locked Windows x64 build."""
from pathlib import Path
import shutil
import subprocess
import sys

OPTIONS = """
--buildtype=release --wrap-mode=nodownload -Ddefault_library=static
-Db_vscrt=mt -Dc_args=-march=x86-64 -Dcpp_args=-march=x86-64
-Dlibmpv=true -Dcplayer=false -Dgpl=false -Dtests=false -Dlua=luajit
-Djavascript=disabled -Dcplugins=disabled -Dwin32-smtc=disabled
-Dd3d11=enabled -Dd3d-hwaccel=enabled -Dwasapi=enabled -Dwin32-threads=enabled
-Dlcms2=enabled -Dzlib=enabled -Dshaderc=enabled -Dspirv-cross=enabled
-Dffmpeg:gpl=disabled -Dffmpeg:nonfree=disabled -Dffmpeg:version3=enabled
-Dffmpeg:codecview_filter=disabled -Dffmpeg:perlin_filter=disabled
-Dffmpeg:programs=disabled -Dffmpeg:tests=disabled -Dffmpeg:d3d11va=enabled
-Dffmpeg:libdav1d=enabled -Dffmpeg:zlib=enabled -Dffmpeg:x86asm=enabled
-Dlibplacebo:demos=false -Dlibplacebo:lcms=enabled -Dlibplacebo:shaderc=enabled
-Dlibplacebo:d3d11=enabled -Dlibplacebo:vulkan=disabled -Dlibplacebo:opengl=disabled
-Dlibass:directwrite=enabled -Dlibass:libunibreak=enabled
-Dfreetype:png=enabled -Dfreetype:zlib=system -Dharfbuzz:freetype=enabled
-Dlcms2:jpeg=disabled -Dlcms2:tiff=disabled
""".split()

PRELUDE = """
add_languages('cpp', native: false)
# Archives built by upstream CMake with the same static CRT and target.
root = meson.project_source_root() / '..'
meson.override_dependency('luajit', declare_dependency(version: '2.1',
    compile_args: ['-I' + root / 'mpv/subprojects/luajit/src'],
    link_args: [root / 'mpv/subprojects/luajit/src/lua51.lib']))
meson.override_dependency('shaderc', declare_dependency(version: '2026.6',
    compile_args: ['-I' + root / 'shaderc/libshaderc/include'],
    link_args: [root / 'sc/libshaderc/shaderc_combined.lib']))
meson.override_dependency('spirv-cross-c-shared', declare_dependency(version: '0.70.0',
    compile_args: ['-I' + root / 'spirv-cross'],
    link_args: [root / 'cross/spirv-cross-c.lib', root / 'cross/spirv-cross-hlsl.lib',
                root / 'cross/spirv-cross-glsl.lib', root / 'cross/spirv-cross-core.lib']))
subproject('zlib')
subproject('libpng')
subproject('libunibreak')
meson.override_dependency('dav1d', subproject('dav1d').get_variable('dav1d_dep'))
meson.override_dependency('lcms2', subproject('lcms2').get_variable('liblcms2_dep'))
subproject('ffmpeg')
subproject('libplacebo')
subproject('freetype', default_options: ['harfbuzz=disabled'])
subproject('fribidi', default_options: ['docs=false', 'tests=false'])
subproject('harfbuzz', default_options: ['tests=disabled', 'cairo=disabled', 'gobject=disabled', 'glib=disabled'])
subproject('libass')
"""

LIBRARIES = {
    'zlib': ('1.4.0.1', 'adler32 compress crc32 deflate gzclose gzlib gzread gzwrite '
             'infback inffast inflate inftrees trees uncompr zutil'),
    'libunibreak': ('8.0.1', 'unibreakbase unibreakdef linebreak linebreakdata linebreakdef '
                    'eastasianwidthdef emojidef graphemebreak wordbreak'),
    'libpng': ('1.8.0', 'png pngerror pngget pngmem pngpread pngread pngrio pngrtran '
               'pngrutil pngset pngsimd pngtrans pngwio pngwrite pngwtran pngwutil'),
}


def integrate():
    # Match the upstream x86 Makefile CONFIG_GPL guards. The locked Meson
    # port otherwise compiles these assembly files even in a non-GPL build.
    for library, before, after in [
        ("libavcodec", "files('flacencdsp_init.c','flac_dsp_gpl.asm')", "files('flacencdsp_init.c')"),
        ("libavfilter", "  'removegrain_filter' : files('vf_removegrain.asm','vf_removegrain_init.c'),\n", ""),
    ]:
        recipe = Path("mpv/subprojects/ffmpeg") / library / "x86/meson.build"
        text = recipe.read_text()
        if text.count(before) != 1:
            raise ValueError(f"Review GPL guards in {recipe}")
        recipe.write_text(text.replace(before, after), newline="\n")
    for name, (version, stems) in LIBRARIES.items():
        directory = Path('mpv/subprojects') / name
        if name == 'libpng':
            shutil.copyfile(directory / 'pnglibconf.h.prebuilt', directory / 'pnglibconf.h')
        folder = 'src' if name == 'libunibreak' else '.'
        files = [f'{folder}/{stem}.c' for stem in stems.split()]
        deps = "dependency('zlib')" if name == 'libpng' else '[]'
        (directory / 'meson.build').write_text(f"""project('{name}', 'c', version: '{version}')
inc = include_directories('{folder}')
lib = static_library('{name}', {files}, include_directories: inc, dependencies: {deps})
meson.override_dependency('{name}', declare_dependency(link_with: lib, include_directories: inc))
""")
    build = Path('mpv/meson.build')
    original = Path('mpv-original.build')
    if not original.exists():
        shutil.copyfile(build, original)
    data = original.read_text()
    for before, after in [
        ('# ffmpeg\n', PRELUDE + '\n# ffmpeg\n'),
        ("libmpv = library(", "libmpv = shared_library("),
        ("'libmpv-' + get_option('default_library')", "'libmpv-shared'"),
        ("link_args: cc.get_supported_link_arguments(['-Wl,-Bsymbolic']),",
         "link_args: ['-Wl,/map:mpv.map', '-Wl,/reproduce:mpv-link.tar', '-Wl,/verbose'],"),
    ]:
        if data.count(before) != 1:
            raise ValueError(f'Unexpected mpv source at {before}')
        data = data.replace(before, after)
    build.write_text(data, newline='\n')


if __name__ == '__main__':
    integrate()
    shutil.copyfile(Path(__file__).with_name('isolated.ini'), 'isolated.ini')
    subprocess.run(['meson', 'setup', '--native-file', 'isolated.ini', *sys.argv[1:],
                    'out', 'mpv', *OPTIONS], check=True)
