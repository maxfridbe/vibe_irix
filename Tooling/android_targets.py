"""Android's four supported NDK ABIs and their artifact/Rust names."""

ANDROID_TARGETS = {
    'armv7': ('armeabi-v7a', 'armv7-linux-androideabi'),
    'armv8': ('arm64-v8a', 'aarch64-linux-android'),
    'x86': ('x86', 'i686-linux-android'),
    'x86_64': ('x86_64', 'x86_64-linux-android'),
}


def check_apk_abi(names, architecture):
    """Reject stale or mixed-ABI cargo-apk output before it can be relabelled."""
    expected = ANDROID_TARGETS[architecture][0]
    actual = {name.split('/')[1] for name in names
              if name.startswith('lib/') and name.endswith('.so')}
    if actual != {expected}:
        raise ValueError(f'Expected only {expected} native libraries, found {sorted(actual)}')
    library = f'lib/{expected}/libvibe_irix.so'
    if library not in names:
        raise ValueError(f'Missing application library: {library}')
    return library
