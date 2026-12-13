"""Validation of shipped Android packages and native libraries."""
import struct
import zipfile

def check_embedded_assets(apk, library_name, assets):
    """Check that large runtime assets ship inside the ELF without loose copies."""
    library = apk.read(library_name)
    for relative, data in assets:
        if "assets/" + relative in apk.namelist():
            raise ValueError(f"Redundant APK asset: {relative}")
        if data not in library:
            raise ValueError(f"Missing embedded asset: {relative}")


def check_js_value_representation(library):
    """Reject the known incompatible Boa path in the actual shipped ELF."""
    if b'this platform is not compatible with a nan-boxed' in library:
        raise ValueError('Native library contains incompatible Boa NaN-boxing; rebuild with jsvalue-enum')

def check_resource_table(path):
    with zipfile.ZipFile(path) as apk:
        entry = apk.getinfo("resources.arsc")
        if entry.compress_type != zipfile.ZIP_STORED:
            raise ValueError("resources.arsc is compressed; Android 11+ rejects installation")
        with open(path, "rb") as stream:
            stream.seek(entry.header_offset)
            header = stream.read(30)
        if header[:4] != b"PK\x03\x04":
            raise ValueError("Invalid resource-table ZIP header")
        name_length, extra_length = struct.unpack_from("<HH", header, 26)
        data_offset = entry.header_offset + 30 + name_length + extra_length
        if data_offset % 4:
            raise ValueError("resources.arsc is not four-byte aligned")


def check_static_cpp_symbols(symbol_table):
    """Our single native library must contain its C++ runtime, except Bionic hooks."""
    bionic = {"__cxa_atexit", "__cxa_finalize", "__cxa_thread_atexit_impl"}
    unresolved = set()
    for line in symbol_table.splitlines():
        fields = line.split()
        if len(fields) < 8 or fields[4] != "GLOBAL" or fields[6] != "UND":
            continue
        name = fields[7].split("@")[0]
        if name.startswith(("_Z", "__cxa_", "__gxx_")) and name not in bionic:
            unresolved.add(name)
    if unresolved:
        raise ValueError("Unresolved C++ runtime symbols (Android dlopen would fail): " + ", ".join(sorted(unresolved)))
