import ctypes as C
import json
import sys
import weakref
from pathlib import Path

_filename = {
    "darwin": "librusmorph_bindings.dylib",
    "linux": "librusmorph_bindings.so",
    "win32": "rusmorph_bindings.dll",
}.get(sys.platform)
if _filename is None:
    raise ImportError(f"rusmorph не поддерживает платформу {sys.platform}")
_library_dir = Path(__file__).resolve().parent / "../../target/release"
_lib = C.CDLL(str(_library_dir / _filename))
_ptr, _cstring, _size_t = C.c_void_p, C.c_char_p, C.c_size_t


def _bind(name, return_type, *argument_types):
    function = getattr(_lib, "rm_" + name)
    function.restype = return_type
    function.argtypes = argument_types
    return function


def _fallible(name, return_type, *argument_types):
    return _bind(name, return_type, *argument_types, C.POINTER(_ptr))


_new = _fallible("analyzer_new", _ptr)
_parse = _fallible("parse", _ptr, _ptr, _cstring, C.POINTER(_size_t))
_reading = _fallible("reading", _ptr, _ptr, _size_t, _cstring)
_derive = _fallible("derive", _ptr, _ptr, _size_t, _cstring, _cstring, C.POINTER(_size_t))
_words = _fallible("words", _ptr, _ptr, _cstring, _cstring, _cstring)
_known = _fallible("word_is_known", C.c_bool, _ptr, _cstring)
_parse_fio = _fallible("parse_fio", _ptr, _ptr, _cstring, _cstring)
_inflect_fio = _fallible("inflect_fio", _ptr, _ptr, _cstring, _cstring)
_fio = _fallible("fio", _ptr, _ptr, _cstring, _cstring)
_grammemes = _fallible("grammemes", _ptr)
_notice_kinds = _fallible("notice_kinds", _ptr)
_free_text = _bind("string_free", None, _ptr)
_free_analyzer = _bind("analyzer_free", None, _ptr)
_free_readings = _bind("readings_free", None, _ptr)
_free_fio = _bind("fio_free", None, _ptr)


class Error(Exception):
    def __init__(self, message, *, kind="InvalidInput", reason=None):
        super().__init__(message)
        self.kind = kind
        self.reason = reason


class InitializationError(Error):
    pass


def _utf8(text):
    if not isinstance(text, str):
        raise TypeError("ожидается строка")
    if "\0" in text:
        raise Error("строка содержит нулевой символ (NUL)")
    return text.encode()


def _take_text(pointer):
    try:
        return C.string_at(pointer).decode()
    finally:
        _free_text(pointer)


def _call(function, *args):
    error = _ptr()
    result = function(*args, C.byref(error))
    if error.value:
        header, separator, message = _take_text(error.value).partition("\n")
        if not separator:
            raise Error(header)
        kind, _, reason = header.partition(".")
        error_type = InitializationError if kind == "Initialization" else Error
        raise error_type(message, kind=kind, reason=reason or None)
    return result


def _call_json(function, *args):
    return json.loads(_take_text(_call(function, *args)))


class _Handle:
    def __init__(self, pointer, release):
        self.ptr = pointer
        weakref.finalize(self, release, pointer).atexit = False

    def __deepcopy__(self, memo):
        return self

    def __reduce_ex__(self, protocol):
        raise TypeError("дескрипторы rusmorph нельзя сериализовать с помощью pickle")


def analyzer():
    return _Handle(_call(_new), _free_analyzer)


def _readings(function, *args):
    count = _size_t()
    handle = _Handle(_call(function, *args, C.byref(count)), _free_readings)
    return handle, count.value


def parse(handle, word):
    return _readings(_parse, handle.ptr, _utf8(word))


def reading(handle, index, attribute):
    return _take_text(_call(_reading, handle.ptr, index, attribute))


def tag(handle, index):
    return _call_json(_reading, handle.ptr, index, b"tag")


def derive(handle, index, operation, argument):
    return _readings(_derive, handle.ptr, index, operation, _utf8(argument))


def word_is_known(handle, word):
    return _call(_known, handle.ptr, _utf8(word))


def words(handle, operation, word, options=None):
    encoded_options = json.dumps(options).encode() if options is not None else b""
    return _call_json(_words, handle.ptr, operation, _utf8(word), encoded_options)


def _encode_fio_input(source, gender):
    return json.dumps(source, ensure_ascii=False).encode(), _utf8(gender)


def parse_fio(handle, source, gender):
    pointer = _call(_parse_fio, handle.ptr, *_encode_fio_input(source, gender))
    return _Handle(pointer, _free_fio)


def inflect_fio(handle, source, gender):
    return _call_json(_inflect_fio, handle.ptr, *_encode_fio_input(source, gender))


def fio(handle, operation, argument):
    return _call_json(_fio, handle.ptr, operation, _utf8(argument))


def grammemes():
    return _call_json(_grammemes)


def notice_kinds():
    return _call_json(_notice_kinds)
