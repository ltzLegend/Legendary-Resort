"""Windows folder selection for the standalone tester. No Tk or pip required."""
from pathlib import Path


def _check_hr(result):
    code = result & 0xFFFFFFFF
    if code == 0x800704C7:  # HRESULT_FROM_WIN32(ERROR_CANCELLED)
        raise RuntimeError("Folder selection cancelled. Nothing started.")
    if code & 0x80000000:
        raise OSError(f"Windows folder chooser returned 0x{code:08X}")


def _choose_windows(label):
    import ctypes as c
    from uuid import UUID

    # FileOpenDialog and IFileOpenDialog, with the Windows SDK vtable order.
    clsid = c.create_string_buffer(UUID("dc1c5a9c-e88a-4dde-a5a1-60f82a20aef7").bytes_le)
    iid = c.create_string_buffer(UUID("d57c7288-d4ad-4768-be02-9d969532d960").bytes_le)
    ptr, word, hr = c.c_void_p, c.c_uint32, c.c_int32
    ole = c.WinDLL("ole32.dll")
    ole.CoInitializeEx.argtypes = (ptr, word)
    ole.CoInitializeEx.restype = hr
    ole.CoCreateInstance.argtypes = (ptr, ptr, word, ptr, c.POINTER(ptr))
    ole.CoCreateInstance.restype = hr
    ole.CoTaskMemFree.argtypes = (ptr,)
    ole.CoTaskMemFree.restype = None
    ole.CoUninitialize.argtypes = ()
    ole.CoUninitialize.restype = None

    def invoke(obj, index, types=(), *args):
        table = c.cast(obj, c.POINTER(c.POINTER(ptr)))[0]
        method = c.WINFUNCTYPE(hr, ptr, *types)(table[index])
        result = method(obj, *args)
        if index != 2:  # IUnknown::Release returns the remaining reference count.
            _check_hr(result)

    dialog, item, path = ptr(), ptr(), ptr()
    flags = word()
    _check_hr(ole.CoInitializeEx(None, 2))  # COINIT_APARTMENTTHREADED
    try:
        _check_hr(ole.CoCreateInstance(clsid, None, 1, iid, c.byref(dialog)))
        invoke(dialog, 10, (c.POINTER(word),), c.byref(flags))  # GetOptions
        # Pick existing filesystem folders, without populating Recent Items.
        invoke(dialog, 9, (word,), flags.value | 0x20 | 0x40 | 0x800 | 0x02000000)
        invoke(dialog, 17, (c.c_wchar_p,), label)  # SetTitle
        invoke(dialog, 3, (ptr,), None)  # Show
        invoke(dialog, 20, (c.POINTER(ptr),), c.byref(item))  # GetResult
        # IShellItem::GetDisplayName(SIGDN_FILESYSPATH)
        invoke(item, 5, (word, c.POINTER(ptr)), 0x80058000, c.byref(path))
        if not path:
            raise OSError("Windows did not return a filesystem path")
        return c.wstring_at(path)
    finally:
        if path:
            ole.CoTaskMemFree(path)
        if item:
            invoke(item, 2)
        if dialog:
            invoke(dialog, 2)
        ole.CoUninitialize()


def pick(label: str) -> Path:
    """Choose an existing folder. An explicit Cancel always ends selection."""
    print(label, flush=True)
    try:
        value = _choose_windows(label)
    except (ImportError, OSError, AttributeError) as exc:
        print(f"Cannot open the folder chooser ({exc}).")
        try:
            value = input("Paste the folder path, or press Enter to cancel. ")
        except (EOFError, KeyboardInterrupt) as error:
            raise RuntimeError("Folder selection cancelled. Nothing started.") from error
    value = value.strip().strip('"').strip() if value else ""
    if not value:
        raise RuntimeError("Folder selection cancelled. Nothing started.")
    try:
        selected = Path(value).expanduser().resolve(strict=True)
        if selected.is_dir():
            return selected
    except (OSError, ValueError, RuntimeError):
        pass
    raise RuntimeError(f"{label}  Cannot open the selected folder: {value}")


def choose_install(label: str, marker: str, candidates: list[Path]) -> Path:
    """Prefer one known install. Ask if independent valid roots conflict."""
    relative = Path(marker)
    if relative.anchor or not relative.parts or ".." in relative.parts:
        raise ValueError("The install marker must be a relative file path.")
    found = set()
    for candidate in candidates:
        if not candidate:
            continue
        try:
            root = Path(candidate).expanduser().resolve(strict=True)
            if (root / relative).is_file():
                found.add(root)
        except (OSError, ValueError, RuntimeError):
            continue
    # Only parents that also passed the marker check can hide nested copies.
    roots = [p for p in found if found.isdisjoint(p.parents)]
    if len(roots) == 1:
        return roots[0]
    message = f"{label}  Select the folder containing {relative}."
    selected = pick(message)
    try:
        if (selected / relative).is_file():
            return selected
    except OSError:
        pass
    raise RuntimeError(f"{label}  Missing {relative} in {selected}. Choose its install folder.")
