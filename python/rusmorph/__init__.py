from collections import namedtuple
from dataclasses import dataclass

from . import _native
from ._native import Error, InitializationError

Error.__module__ = InitializationError.__module__ = __name__
_MAX_U64 = (1 << 64) - 1


class Case(str):
    def as_str(self):
        return str(self)


class Gender(str):
    def as_str(self):
        return str(self)


class PartKind(str):
    pass


class Method(str):
    pass


class Category(str):
    pass


class LimitError(str):
    pass


def _define_variants(cls, names, lower=False):
    for name in names.split():
        setattr(cls, name, cls(name.lower() if lower else name))


_define_variants(Case, "Nomn Gent Datv Accs Ablt Loct", lower=True)
Case.ALL = (Case.Nomn, Case.Gent, Case.Datv, Case.Accs, Case.Ablt, Case.Loct)
_define_variants(Gender, "Male Female Unknown", lower=True)
_define_variants(PartKind, "FirstName Surname Patronymic")
_define_variants(
    Method,
    "Dictionary KnownPrefix UnknownPrefix KnownSuffix Hyphenated HyphenParticle "
    "HyphenAdverb Initials Number Punctuation Roman Latin Unknown",
)
_define_variants(LimitError, "WordTooLong WorkLimitExceeded ResultLimitExceeded")


class Grammeme(str):
    def name(self):
        return str(self)

    def category(self):
        return _category_by_code[self]

    @classmethod
    def from_name(cls, name):
        return _grammemes_by_code.get(name)


_category_by_code = {}
_grammemes_by_code = {}
for _variant, _code, _category in _native.grammemes():
    _grammeme = Grammeme(_code)
    _grammemes_by_code[_code] = _grammeme
    _category_by_code[_code] = _category
    setattr(Grammeme, _variant, _grammeme)
    if _category and not hasattr(Category, _category):
        setattr(Category, _category, Category(_category))

Grammeme.ALL = tuple(_grammemes_by_code.values())


class GrammemeSet(frozenset):
    def __new__(cls, codes=()):
        return super().__new__(cls, (_grammemes_by_code[code] for code in codes))

    @classmethod
    def single(cls, g):
        return cls([g])

    def contains(self, g):
        return g in self

    def contains_all(self, other):
        return self.issuperset(other)

    def intersects(self, other):
        return not self.isdisjoint(other)

    def with_grammeme(self, g):
        return self.union([g])

    def without(self, g):
        return self.difference([g])

    def union(self, other):
        return GrammemeSet(super().union(other))

    def intersection(self, other):
        return GrammemeSet(super().intersection(other))

    def difference(self, other):
        return GrammemeSet(super().difference(other))

    def len(self):
        return len(self)

    def is_empty(self):
        return not self

    def iter(self):
        return (grammeme for grammeme in Grammeme.ALL if grammeme in self)

    __iter__ = iter

    def of_category(self, category):
        return next((grammeme for grammeme in self if grammeme.category() == category), None)


GrammemeSet.EMPTY = GrammemeSet()


class Tag:
    _POS, _GENDER, _NUMBER, _CASE, _PERSON, _TENSE = range(6)

    def __init__(self, text, codes, features):
        self._text = text
        self._grammemes = GrammemeSet(codes)
        self._features = tuple(Grammeme.from_name(code) for code in features)

    def as_str(self):
        return self._text

    def grammemes(self):
        return self._grammemes

    def contains(self, g):
        return self._grammemes.contains(g)

    def contains_all(self, other):
        return self._grammemes.contains_all(other)

    def pos(self):
        return self._features[self._POS]

    def gender(self):
        return self._features[self._GENDER]

    def grammatical_number(self):
        return self._features[self._NUMBER]

    def case(self):
        return self._features[self._CASE]

    def person(self):
        return self._features[self._PERSON]

    def tense(self):
        return self._features[self._TENSE]


class Cases(namedtuple("Cases", "nominative genitive dative accusative instrumental prepositional")):
    def get(self, case):
        try:
            index = Case.ALL.index(case)
        except ValueError:
            raise ValueError("неизвестный падеж") from None
        return self[index]


Part = namedtuple("Part", "kind text")
WordVariant = namedtuple("WordVariant", "normal_form forms is_known")
WordForms = namedtuple("WordForms", "singular plural")
FioForm = namedtuple("FioForm", "value notices")
FioForms = namedtuple("FioForms", "forms gender parts")


@dataclass(frozen=True)
class NoticeKind:
    _code: str
    _message: str

    def code(self):
        return self._code

    def message(self):
        return self._message


for _variant, _code, _message in _native.notice_kinds():
    setattr(NoticeKind, _variant, NoticeKind(_code, _message))

Notice = namedtuple("Notice", "kind fragment alternatives")


@dataclass
class SuggestOptions:
    max_distance: int | None = None
    limit: int | None = None


class FioInput:
    def __init__(self, source, gender="unknown"):
        self._source, self._gender = source, gender

    @classmethod
    def parts(cls, parts):
        return cls(list(parts))

    def with_gender(self, gender):
        return FioInput(self._source, gender)


def _fio_source_and_gender(value):
    if isinstance(value, str):
        return value, Gender.Unknown
    return value._source, value._gender


def _notices(rows):
    return [Notice(NoticeKind(*kind), fragment, alternatives) for kind, fragment, alternatives in rows]


def _fio_form(row):
    value, notices = row
    return FioForm(value, _notices(notices))


def _fio_forms(row):
    forms, gender, parts = row
    return FioForms(Cases(*map(_fio_form, forms)), Gender(gender), [Part(*part) for part in parts])


class FioParse:
    def __init__(self):
        raise TypeError("для получения FioParse вызовите MorphAnalyzer.parse_fio()")

    @classmethod
    def _from_native(cls, handle):
        result = object.__new__(cls)
        result._handle = handle
        return result

    def _get(self, operation, argument=""):
        return _native.fio(self._handle, operation, argument)

    def parts(self):
        return [Part(*part) for part in self._get(b"parts")]

    def gender(self):
        return Gender(self._get(b"gender"))

    def notices(self):
        return _notices(self._get(b"notices"))

    def inflect(self, case):
        return _fio_form(self._get(b"inflect", case))

    def all_cases(self):
        return _fio_forms(self._get(b"all_cases"))


def _readings(handle, count):
    return [Parse._from_native(handle, index) for index in range(count)]


class Parse:
    def __init__(self):
        raise TypeError("для получения Parse вызовите MorphAnalyzer.parse()")

    @classmethod
    def _from_native(cls, handle, index):
        result = object.__new__(cls)
        result._handle = handle
        result._index = index
        return result

    def _get(self, attribute):
        return _native.reading(self._handle, self._index, attribute)

    def _forms(self, operation, argument=""):
        return _readings(*_native.derive(self._handle, self._index, operation, argument))

    def word(self):
        return self._get(b"word")

    def normal_form(self):
        return self._get(b"normal_form")

    def score(self):
        return float(self._get(b"score"))

    def method(self):
        return Method(self._get(b"method"))

    def is_known(self):
        return self._get(b"is_known") == "1"

    def tag(self):
        return Tag(*_native.tag(self._handle, self._index))

    def normalized(self):
        return self._forms(b"normalized")[0]

    def lexeme(self):
        return self._forms(b"lexeme")

    def inflect(self, grammemes):
        if isinstance(grammemes, str):
            raise TypeError("ожидается коллекция кодов граммем")
        codes = tuple(grammemes)
        for code in codes:
            if code not in _grammemes_by_code:
                raise Error(f"неизвестный код граммемы: {code}")
        forms = self._forms(b"inflect", " ".join(codes))
        return forms[0] if forms else None

    def make_agree_with_number(self, number):
        if type(number) is not int or not 0 <= number <= _MAX_U64:
            raise Error("ожидается целое число от 0 до 18446744073709551615")
        forms = self._forms(b"make_agree_with_number", str(number))
        return forms[0] if forms else None


def _word_variants(rows):
    return [
        WordVariant(normal_form, Cases(*case_forms), is_known)
        for normal_form, case_forms, is_known in rows
    ]


class MorphAnalyzer:
    def __init__(self):
        self._handle = _native.analyzer()

    def parse(self, word):
        return _readings(*_native.parse(self._handle, word))

    def word_is_known(self, word):
        return _native.word_is_known(self._handle, word)

    def normal_forms(self, word):
        return _native.words(self._handle, b"normal_forms", word)

    def suggest(self, word):
        return _native.words(self._handle, b"suggest", word)

    def suggest_with_options(self, word, options):
        return _native.words(self._handle, b"suggest_with_options", word, [options.max_distance, options.limit])

    def inflect_word(self, word):
        singular, plural = _native.words(self._handle, b"inflect_word", word)
        return WordForms(_word_variants(singular), _word_variants(plural))

    def parse_fio(self, value):
        return FioParse._from_native(_native.parse_fio(self._handle, *_fio_source_and_gender(value)))

    def inflect_fio(self, value):
        return _fio_forms(_native.inflect_fio(self._handle, *_fio_source_and_gender(value)))


def analyzer():
    return MorphAnalyzer()


Analyzer = MorphAnalyzer
