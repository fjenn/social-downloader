"""Dump yt-dlp extractor metadata as JSON (used by scripts/gen-sites.ts).

Run with the Python interpreter that has yt-dlp installed, e.g.
  $(head -1 "$(command -v yt-dlp)" | cut -c3-) scripts/dump-extractors.py
"""
import json
import sys

import yt_dlp
from yt_dlp.extractor import gen_extractor_classes


def real(cls):
    return getattr(cls, 'real_class', cls)


def patterns(cls):
    value = getattr(cls, '_VALID_URL', None)
    if not value:
        return []
    if isinstance(value, (list, tuple)):
        return [v for v in value if isinstance(v, str)]
    return [value] if isinstance(value, str) else []


def tests(cls):
    out = []
    for test in getattr(cls, '_TESTS', None) or []:
        if not isinstance(test, dict) or not isinstance(test.get('url'), str):
            continue
        info = test.get('info_dict') or {}
        out.append({
            'url': test['url'],
            'onlyMatching': bool(test.get('only_matching')),
            'skip': str(test['skip']) if test.get('skip') else None,
            'ageLimit': info.get('age_limit') if isinstance(info, dict) else None,
        })
    return out


extractors = []
for lazy in gen_extractor_classes():
    cls = real(lazy)
    if cls.__name__ == 'GenericIE':
        continue
    desc = cls.IE_DESC if isinstance(cls.IE_DESC, str) else None
    extractors.append({
        'name': cls.IE_NAME,
        'className': cls.__name__,
        'desc': desc,
        'working': bool(cls._WORKING),
        'netrc': getattr(cls, '_NETRC_MACHINE', None),
        'ageLimit': getattr(cls, 'age_limit', None) or getattr(cls, '_AGE_LIMIT', None),
        'patterns': patterns(cls),
        'tests': tests(cls),
    })

json.dump({'version': yt_dlp.version.__version__, 'extractors': extractors}, sys.stdout)
