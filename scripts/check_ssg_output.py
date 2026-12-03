from datetime import datetime, timezone
from email.utils import format_datetime
from html.parser import HTMLParser
from pathlib import Path
import json
import sys
from urllib.parse import urlparse
import xml.etree.ElementTree as ElementTree


SITE_ORIGIN = "https://tools.cosmol.org"
FEED_URL = f"{SITE_ORIGIN}/feed.xml"
CONTENT_NAMESPACE = "http://purl.org/rss/1.0/modules/content/"
ATOM_NAMESPACE = "http://www.w3.org/2005/Atom"
ARTICLE_METADATA_PATH = Path(__file__).resolve().parents[1] / "content" / "articles.json"
INDEXNOW_KEY = "b2d03e0f-cc00-4050-8e29-3316108be26b"
INDEXNOW_KEY_FILE = f"{INDEXNOW_KEY}.txt"
ARTICLE_RESOURCE_LINKS = {
    "Source repository": "https://github.com/cosmol-studio/COSMolKit",
    "Documentation": "https://kit.cosmol.org/",
    "Web tools": "https://tools.cosmol.org/",
    "Rust crate": "https://crates.io/crates/cosmolkit",
    "Python package": "https://pypi.org/project/cosmolkit/",
}
PAGES = {
    "/": "COSMol Studio — Browser-Native Rust Cheminformatics",
    "/tools": "Browser-Based Cheminformatics Tools Powered by Rust — COSMolKit",
    "/smiles-to-svg": "SMILES to SVG — Molecular Structure Renderer | COSMolKit",
    "/format-converter": "Molecular Format Converter — SDF, SMILES, MOL2, PDB | COSMolKit",
    "/smiles-converter": "SMILES Converter Online — Powered by Rust | COSMolKit",
    "/sdf-to-smiles": "SDF to SMILES Converter Online — Powered by Rust | COSMolKit",
    "/mol-to-smiles": "MOL to SMILES Converter Online — Powered by Rust | COSMolKit",
    "/mol2-to-smiles": "MOL2 to SMILES Converter Online — Powered by Rust | COSMolKit",
    "/pdb-to-smiles": "PDB to SMILES Converter Online — Powered by Rust | COSMolKit",
    "/mmcif-to-smiles": "mmCIF to SMILES Converter Online — Powered by Rust | COSMolKit",
    "/xyz-to-smiles": "XYZ to SMILES Converter Online — Powered by Rust | COSMolKit",
    "/smiles-to-sdf": "SMILES to SDF Converter Online — Powered by Rust | COSMolKit",
    "/smiles-to-sdf-v3000": "SMILES to SDF V3000 Converter Online — Powered by Rust | COSMolKit",
    "/smiles-to-mol": "SMILES to MOL Converter Online — Powered by Rust | COSMolKit",
    "/smiles-to-mol-v3000": "SMILES to MOL V3000 Converter Online — Powered by Rust | COSMolKit",
    "/smiles-to-pdb": "SMILES to PDB Converter Online — Powered by Rust | COSMolKit",
    "/mol-to-sdf": "MOL to SDF Converter Online — Powered by Rust | COSMolKit",
    "/mol-to-sdf-v3000": "MOL to SDF V3000 Converter Online — Powered by Rust | COSMolKit",
    "/mol-to-pdb": "MOL to PDB Converter Online — Powered by Rust | COSMolKit",
    "/mol-to-svg": "MOL to SVG Converter Online — Powered by Rust | COSMolKit",
    "/mol2-to-mol": "MOL2 to MOL Converter Online — Powered by Rust | COSMolKit",
    "/mol2-to-mol-v3000": "MOL2 to MOL V3000 Converter Online — Powered by Rust | COSMolKit",
    "/mol2-to-sdf": "MOL2 to SDF Converter Online — Powered by Rust | COSMolKit",
    "/mol2-to-sdf-v3000": "MOL2 to SDF V3000 Converter Online — Powered by Rust | COSMolKit",
    "/mol2-to-pdb": "MOL2 to PDB Converter Online — Powered by Rust | COSMolKit",
    "/sdf-to-mol": "SDF to MOL Converter Online — Powered by Rust | COSMolKit",
    "/sdf-to-mol-v3000": "SDF to MOL V3000 Converter Online — Powered by Rust | COSMolKit",
    "/sdf-to-pdb": "SDF to PDB Converter Online — Powered by Rust | COSMolKit",
    "/sdf-to-svg": "SDF to SVG Converter Online — Powered by Rust | COSMolKit",
    "/pdb-to-mol": "PDB to MOL Converter Online — Powered by Rust | COSMolKit",
    "/pdb-to-mol-v3000": "PDB to MOL V3000 Converter Online — Powered by Rust | COSMolKit",
    "/pdb-to-sdf": "PDB to SDF Converter Online — Powered by Rust | COSMolKit",
    "/pdb-to-sdf-v3000": "PDB to SDF V3000 Converter Online — Powered by Rust | COSMolKit",
    "/mmcif-to-mol": "mmCIF to MOL Converter Online — Powered by Rust | COSMolKit",
    "/mmcif-to-mol-v3000": "mmCIF to MOL V3000 Converter Online — Powered by Rust | COSMolKit",
    "/mmcif-to-sdf": "mmCIF to SDF Converter Online — Powered by Rust | COSMolKit",
    "/mmcif-to-sdf-v3000": "mmCIF to SDF V3000 Converter Online — Powered by Rust | COSMolKit",
    "/mmcif-to-pdb": "mmCIF to PDB Converter Online — Powered by Rust | COSMolKit",
    "/xyz-to-sdf": "XYZ to SDF Converter Online — Powered by Rust | COSMolKit",
    "/xyz-to-mol": "XYZ to MOL Converter Online — Powered by Rust | COSMolKit",
    "/xyz-to-mol-v3000": "XYZ to MOL V3000 Converter Online — Powered by Rust | COSMolKit",
    "/xyz-to-sdf-v3000": "XYZ to SDF V3000 Converter Online — Powered by Rust | COSMolKit",
    "/xyz-to-pdb": "XYZ to PDB Converter Online — Powered by Rust | COSMolKit",
    "/conformer-generator": "SMILES to 3D Conformer — Browser ETKDG Generator | COSMolKit",
    "/protein-viewer": "Protein Structure Viewer — PDB & mmCIF in Your Browser | COSMolKit",
    "/inchi": "InChI Converter — InChI, InChIKey & Molecular Structure | COSMolKit",
    "/molecular-properties": "Molecular Properties Calculator — MW, TPSA, logP | COSMolKit",
    "/smiles-canonicalizer": "SMILES Canonicalizer — Canonical & Isomeric SMILES | COSMolKit",
    "/check-pains": "Check PAINS — Screen SMILES for PAINS Alerts | COSMolKit",
    "/ecosystem": "COSMol Ecosystem | Browser-Native Rust Cheminformatics",
    "/blog": "COSMolKit Blog — Rust Cheminformatics Notes",
    "/rust-cheminformatics": "Rust Cheminformatics Beyond RDKit | COSMolKit",
    "/rust-cheminformatics-state-management": "Rust Cheminformatics State Management | COSMolKit",
    "/rust-cheminformatics-source-porting": "Porting RDKit Chemistry Semantics to Rust | COSMolKit",
    "/validation": "COSMolKit Validation: ChEMBL 37 vs RDKit | COSMolKit",
}
PLACEHOLDER_PAGES = {}
CONVERSION_PRESETS = {
    "/smiles-converter": ("smiles", "sdf-v2000"),
    "/sdf-to-smiles": ("sdf", "smiles"),
    "/mol-to-smiles": ("mol", "smiles"),
    "/mol2-to-smiles": ("mol2", "smiles"),
    "/pdb-to-smiles": ("pdb", "smiles"),
    "/mmcif-to-smiles": ("mmcif", "smiles"),
    "/xyz-to-smiles": ("xyz", "smiles"),
    "/smiles-to-sdf": ("smiles", "sdf-v2000"),
    "/smiles-to-sdf-v3000": ("smiles", "sdf-v3000"),
    "/smiles-to-mol": ("smiles", "mol-v2000"),
    "/smiles-to-mol-v3000": ("smiles", "mol-v3000"),
    "/smiles-to-pdb": ("smiles", "pdb"),
    "/mol-to-sdf": ("mol", "sdf-v2000"),
    "/mol-to-sdf-v3000": ("mol", "sdf-v3000"),
    "/mol-to-pdb": ("mol", "pdb"),
    "/mol-to-svg": ("mol", "svg"),
    "/mol2-to-mol": ("mol2", "mol-v2000"),
    "/mol2-to-mol-v3000": ("mol2", "mol-v3000"),
    "/mol2-to-sdf": ("mol2", "sdf-v2000"),
    "/mol2-to-sdf-v3000": ("mol2", "sdf-v3000"),
    "/mol2-to-pdb": ("mol2", "pdb"),
    "/sdf-to-mol": ("sdf", "mol-v2000"),
    "/sdf-to-mol-v3000": ("sdf", "mol-v3000"),
    "/sdf-to-pdb": ("sdf", "pdb"),
    "/sdf-to-svg": ("sdf", "svg"),
    "/pdb-to-mol": ("pdb", "mol-v2000"),
    "/pdb-to-mol-v3000": ("pdb", "mol-v3000"),
    "/pdb-to-sdf": ("pdb", "sdf-v2000"),
    "/pdb-to-sdf-v3000": ("pdb", "sdf-v3000"),
    "/mmcif-to-mol": ("mmcif", "mol-v2000"),
    "/mmcif-to-mol-v3000": ("mmcif", "mol-v3000"),
    "/mmcif-to-sdf": ("mmcif", "sdf-v2000"),
    "/mmcif-to-sdf-v3000": ("mmcif", "sdf-v3000"),
    "/mmcif-to-pdb": ("mmcif", "pdb"),
    "/xyz-to-sdf": ("xyz", "sdf-v2000"),
    "/xyz-to-mol": ("xyz", "mol-v2000"),
    "/xyz-to-mol-v3000": ("xyz", "mol-v3000"),
    "/xyz-to-sdf-v3000": ("xyz", "sdf-v3000"),
    "/xyz-to-pdb": ("xyz", "pdb"),
}
SEARCH_PHRASES = {
    "/": ("rust", "cheminformatics", "browser-native"),
    "/tools": ("rust", "cheminformatics", "browser-based"),
    "/ecosystem": ("rust", "cheminformatics", "browser-native"),
}
CARD_ICONS = {
    "/": ("depiction", "format", "conformer", "identifier"),
    "/tools": (
        "depiction",
        "format",
        "conformer",
        "identifier",
        "properties",
        "canonical",
        "filter-alert",
    ),
}


class SeoParser(HTMLParser):
    def __init__(self):
        super().__init__()
        self.in_title = False
        self.in_h1 = False
        self.in_body = False
        self.title_count = 0
        self.title = ""
        self.h1 = ""
        self.body_text = ""
        self.description = None
        self.descriptions = []
        self.canonical = None
        self.canonicals = []
        self.feed_links = []
        self.keywords = []
        self.robots = None
        self.robots_values = []
        self.open_graph = {}
        self.empty_resource_links = []
        self.image_sources = []
        self.card_icons = []
        self.current_select = None
        self.selected_options = {}

    def handle_starttag(self, tag, attrs):
        attributes = dict(attrs)
        if tag == "title":
            self.in_title = True
            self.title_count += 1
        elif tag == "body":
            self.in_body = True
        elif tag == "h1":
            self.in_h1 = True
        elif tag == "meta" and attributes.get("name") == "description":
            self.description = attributes.get("content")
            self.descriptions.append(self.description)
        elif tag == "meta" and attributes.get("name") == "keywords":
            self.keywords.append(attributes.get("content"))
        elif tag == "meta" and attributes.get("name") == "robots":
            self.robots = attributes.get("content")
            self.robots_values.append(self.robots)
        elif tag == "meta" and attributes.get("property"):
            prop = attributes["property"]
            self.open_graph.setdefault(prop, []).append(attributes.get("content"))
        elif tag == "link":
            rel = attributes.get("rel")
            href = attributes.get("href")
            if rel == "canonical":
                self.canonical = href
                self.canonicals.append(href)
            if rel == "alternate" and attributes.get("type") == "application/rss+xml":
                self.feed_links.append(href)
            if rel in {"icon", "stylesheet", "preload"} and not href:
                self.empty_resource_links.append(rel)
        elif tag == "img":
            self.image_sources.append(attributes.get("src", ""))
        elif tag == "svg" and attributes.get("data-card-icon"):
            self.card_icons.append(attributes["data-card-icon"])
        elif tag == "select":
            self.current_select = attributes.get("id")
        elif tag == "option" and self.current_select and "selected" in attributes:
            self.selected_options[self.current_select] = attributes.get("value")

    def handle_endtag(self, tag):
        if tag == "title":
            self.in_title = False
        elif tag == "body":
            self.in_body = False
        elif tag == "h1":
            self.in_h1 = False
        elif tag == "select":
            self.current_select = None

    def handle_data(self, data):
        if self.in_title:
            self.title += data
        if self.in_h1:
            self.h1 += data
        if self.in_body:
            self.body_text += data


class FeedContentParser(HTMLParser):
    def __init__(self):
        super().__init__()
        self.h1_count = 0
        self.invalid_urls = []

    def handle_starttag(self, tag, attrs):
        if tag == "h1":
            self.h1_count += 1

        attributes = dict(attrs)
        for attribute in ("href", "src"):
            value = attributes.get(attribute)
            if value and not self._is_allowed(value):
                self.invalid_urls.append((tag, attribute, value))

        srcset = attributes.get("srcset")
        if srcset:
            for candidate in srcset.split(","):
                value = candidate.strip().split(" ", 1)[0]
                if value and not self._is_allowed(value):
                    self.invalid_urls.append((tag, "srcset", value))

    def handle_startendtag(self, tag, attrs):
        self.handle_starttag(tag, attrs)

    @staticmethod
    def _is_allowed(value):
        if value.startswith("#"):
            return True
        return urlparse(value).scheme in {"https", "mailto"}


class ArticleLinksParser(HTMLParser):
    def __init__(self):
        super().__init__()
        self.in_article = False
        self.in_h2 = False
        self.h2_text = ""
        self.in_resource_section = False
        self.current_link = None
        self.current_link_text = ""
        self.links = []
        self.resource_headings = 0
        self.resource_links = []

    def handle_starttag(self, tag, attrs):
        attributes = dict(attrs)
        if tag == "article":
            self.in_article = True
        elif self.in_article and tag == "h2":
            self.in_h2 = True
            self.h2_text = ""
        elif self.in_article and tag == "a":
            self.current_link = attributes.get("href")
            self.current_link_text = ""
            if self.current_link:
                self.links.append(self.current_link)

    def handle_endtag(self, tag):
        if tag == "article":
            self.in_article = False
            self.in_resource_section = False
        elif self.in_article and tag == "h2" and self.in_h2:
            self.in_h2 = False
            if self.h2_text.strip() == "COSMolKit Resources":
                self.resource_headings += 1
                self.in_resource_section = True
            else:
                self.in_resource_section = False
        elif self.in_article and tag == "a" and self.current_link is not None:
            if self.in_resource_section:
                self.resource_links.append(
                    (self.current_link_text.strip(), self.current_link)
                )
            self.current_link = None
            self.current_link_text = ""

    def handle_data(self, data):
        if self.in_h2:
            self.h2_text += data
        if self.current_link is not None:
            self.current_link_text += data


def canonical_for(route):
    return f"{SITE_ORIGIN}/" if route == "/" else f"{SITE_ORIGIN}{route}"


def public_page_path(public_dir, route):
    return public_dir / "index.html" if route == "/" else public_dir / f"{route.lstrip('/')}.html"


GLOBAL_SEARCH_TERMS = ("rust", "cheminformatics", "cosmolkit")
MIN_META_DESCRIPTION_LENGTH = 120
MAX_META_DESCRIPTION_LENGTH = 160
OPEN_GRAPH_PROPERTIES = ("og:title", "og:description", "og:url", "og:type")


def article_published_at(article):
    value = article.get("published_at")
    if not value:
        return datetime.min.replace(tzinfo=timezone.utc)
    return datetime.fromisoformat(value.replace("Z", "+00:00")).astimezone(timezone.utc)


def validate_feed(public_dir, failures):
    feed_path = public_dir / "feed.xml"
    try:
        root = ElementTree.parse(feed_path).getroot()
    except (OSError, ElementTree.ParseError) as error:
        failures.append(f"feed.xml: invalid or missing RSS XML: {error}")
        return

    if root.tag != "rss" or root.get("version") != "2.0":
        failures.append("feed.xml: expected an RSS 2.0 root element")
        return

    channel = root.find("channel")
    if channel is None:
        failures.append("feed.xml: missing channel")
        return

    metadata = json.loads(ARTICLE_METADATA_PATH.read_text(encoding="utf-8"))
    feed_metadata = metadata["feed"]
    articles = sorted(
        metadata["articles"],
        key=article_published_at,
        reverse=True,
    )
    expected_channel = {
        "title": feed_metadata["title"],
        "link": feed_metadata["link"],
        "description": feed_metadata["description"],
        "language": feed_metadata["language"],
    }
    for tag, expected in expected_channel.items():
        if channel.findtext(tag) != expected:
            failures.append(f"feed.xml: incorrect channel {tag}")

    self_link = channel.find(f"{{{ATOM_NAMESPACE}}}link")
    if self_link is None or self_link.attrib != {
        "href": feed_metadata["self_url"],
        "rel": "self",
        "type": "application/rss+xml",
    }:
        failures.append("feed.xml: missing or incorrect atom self link")

    items = channel.findall("item")
    if len(items) != len(articles):
        failures.append(
            f"feed.xml: expected {len(articles)} items, found {len(items)}"
        )
        return

    guids = set()
    for item, article in zip(items, articles):
        canonical = article["canonical_url"]
        article_page = public_page_path(public_dir, article["path"])
        page_parser = SeoParser()
        page_parser.feed(article_page.read_text(encoding="utf-8"))
        if page_parser.canonical != canonical:
            failures.append(
                f"feed.xml: metadata canonical differs from page for {article['path']}"
            )
        if page_parser.description != article["description"]:
            failures.append(
                f"feed.xml: metadata description differs from page for {article['path']}"
            )

        expected_values = {
            "title": article["title"],
            "link": canonical,
            "guid": canonical,
            "description": article["description"],
        }
        for tag, expected in expected_values.items():
            if item.findtext(tag) != expected:
                failures.append(f"feed.xml: incorrect {tag} for {article['path']}")

        guid = item.find("guid")
        if guid is None or guid.get("isPermaLink") != "true":
            failures.append(f"feed.xml: invalid permalink guid for {article['path']}")
        elif guid.text in guids:
            failures.append(f"feed.xml: duplicate guid {guid.text}")
        else:
            guids.add(guid.text)

        categories = [element.text for element in item.findall("category")]
        if categories != article["tags"]:
            failures.append(f"feed.xml: incorrect categories for {article['path']}")

        expected_published_at = (
            format_datetime(article_published_at(article), usegmt=True)
            if article.get("published_at")
            else None
        )
        if item.findtext("pubDate") != expected_published_at:
            failures.append(f"feed.xml: pubDate does not match metadata for {article['path']}")
        if item.findtext("author") != article.get("author"):
            failures.append(f"feed.xml: author does not match metadata for {article['path']}")

        content = item.findtext(f"{{{CONTENT_NAMESPACE}}}encoded")
        if not content:
            failures.append(f"feed.xml: missing full content for {article['path']}")
            continue
        parser = FeedContentParser()
        parser.feed(content)
        if parser.h1_count:
            failures.append(f"feed.xml: body repeats the title h1 for {article['path']}")
        if parser.invalid_urls:
            failures.append(
                f"feed.xml: non-absolute content URLs for {article['path']}: "
                f"{parser.invalid_urls!r}"
            )


def validate_article_links(public_dir, articles, failures):
    article_by_path = {article["path"]: article for article in articles}
    article_order = {
        article["path"]: (article_published_at(article), index)
        for index, article in enumerate(articles)
    }

    for article in articles:
        html_path = public_page_path(public_dir, article["path"])
        parser = ArticleLinksParser()
        parser.feed(html_path.read_text(encoding="utf-8"))

        if parser.resource_headings != 1:
            failures.append(
                f"{article['path']}: expected one COSMolKit Resources heading, "
                f"found {parser.resource_headings}"
            )

        expected_resources = list(ARTICLE_RESOURCE_LINKS.items())
        if parser.resource_links != expected_resources:
            failures.append(
                f"{article['path']}: resource links do not match the required "
                f"repository, documentation, tools, crate, and package links"
            )

        current_order = article_order[article["path"]]
        for href in parser.links:
            target_path = urlparse(href).path.rstrip("/") or "/"
            target_article = article_by_path.get(target_path)
            if target_article and article_order[target_path] > current_order:
                failures.append(
                    f"{article['path']}: links to later article {target_path}"
                )


def validate_shared_metadata(route, parser, failures):
    if parser.title_count != 1:
        failures.append(f"{route}: expected one title, found {parser.title_count}")

    if len(parser.descriptions) != 1:
        failures.append(
            f"{route}: expected one meta description, found {len(parser.descriptions)}"
        )
    elif not (
        MIN_META_DESCRIPTION_LENGTH
        <= len(parser.description.strip())
        <= MAX_META_DESCRIPTION_LENGTH
    ):
        failures.append(
            f"{route}: meta description length {len(parser.description.strip())} is outside "
            f"{MIN_META_DESCRIPTION_LENGTH}-{MAX_META_DESCRIPTION_LENGTH} characters"
        )

    if len(parser.canonicals) != 1:
        failures.append(
            f"{route}: expected one canonical link, found {len(parser.canonicals)}"
        )
    elif parser.canonical != canonical_for(route):
        failures.append(f"{route}: incorrect canonical {parser.canonical!r}")

    if len(parser.keywords) != 1:
        failures.append(f"{route}: expected one keywords tag, found {len(parser.keywords)}")

    for prop in OPEN_GRAPH_PROPERTIES:
        count = len(parser.open_graph.get(prop, []))
        if count != 1:
            failures.append(f"{route}: expected one {prop} tag, found {count}")

    if parser.feed_links != [FEED_URL]:
        failures.append(
            f"{route}: expected one RSS discovery link to {FEED_URL}, "
            f"found {parser.feed_links!r}"
        )

    if parser.empty_resource_links:
        failures.append(
            f"{route}: empty resource links for {', '.join(parser.empty_resource_links)}"
        )

    normalized_description = (parser.description or "").lower()
    normalized_body = parser.body_text.lower()
    normalized_keywords = " ".join(parser.keywords).lower()
    for term in GLOBAL_SEARCH_TERMS:
        if term not in normalized_description:
            failures.append(f"{route}: description is missing global term {term!r}")
        if term not in normalized_body:
            failures.append(f"{route}: prerendered body is missing global term {term!r}")
        if term not in normalized_keywords:
            failures.append(f"{route}: keywords are missing global term {term!r}")


def validate_url_normalization(public_dir, failures):
    sitemap_path = public_dir / "sitemap.xml"
    redirects_path = public_dir / "_redirects"
    if not sitemap_path.exists() or not redirects_path.exists():
        return

    try:
        root = ElementTree.parse(sitemap_path).getroot()
    except ElementTree.ParseError as error:
        failures.append(f"sitemap.xml: invalid XML while checking URL normalization: {error}")
        return

    redirects = {
        line.strip()
        for line in redirects_path.read_text(encoding="utf-8").splitlines()
        if line.strip() and not line.lstrip().startswith("#")
    }
    namespace = "{http://www.sitemaps.org/schemas/sitemap/0.9}"
    for loc in root.findall(f"{namespace}url/{namespace}loc"):
        value = (loc.text or "").strip()
        parsed = urlparse(value)
        if parsed.path == "/":
            continue
        if parsed.path.endswith("/"):
            failures.append(f"sitemap.xml: URL must not have a trailing slash: {value}")
            continue
        expected_redirect = f"{parsed.path}/ {parsed.path} 301"
        if expected_redirect not in redirects:
            failures.append(
                f"_redirects: missing trailing-slash redirect: {expected_redirect}"
            )


def main():
    public_dir = Path(sys.argv[1] if len(sys.argv) > 1 else "deploy/web/public")
    failures = []

    for route, expected_title in PAGES.items():
        html_path = public_page_path(public_dir, route)
        if not html_path.exists():
            failures.append(f"missing generated page: {html_path}")
            continue

        parser = SeoParser()
        parser.feed(html_path.read_text(encoding="utf-8"))
        validate_shared_metadata(route, parser, failures)
        if parser.robots and "noindex" in parser.robots.lower():
            failures.append(f"{route}: published page must not be noindex")
        if parser.title.strip() != expected_title:
            failures.append(f"{route}: incorrect title {parser.title.strip()!r}")
        for phrase in SEARCH_PHRASES.get(route, ()):
            if phrase not in parser.title.lower():
                failures.append(f"{route}: title is missing {phrase!r}")
            if phrase not in parser.description.lower():
                failures.append(f"{route}: description is missing {phrase!r}")
            if phrase not in parser.body_text.lower():
                failures.append(f"{route}: prerendered body is missing {phrase!r}")
        if route == "/rust-cheminformatics":
            for phrase in (
                "value semantics",
                "copy-on-write",
                "opparts",
            ):
                if phrase not in parser.body_text.lower():
                    failures.append(
                        f"{route}: prerendered article is missing {phrase!r}"
                    )
        if route == "/rust-cheminformatics-state-management":
            for phrase in (
                "operation contracts",
                "opparts",
                "removehs(sanitize=false)",
            ):
                if phrase not in parser.body_text.lower():
                    failures.append(
                        f"{route}: prerendered article is missing {phrase!r}"
                    )
        if route == "/rust-cheminformatics-source-porting":
            for phrase in (
                "corpus acts as auditor",
                "source-reproduction protocol",
                "first divergent state boundary",
            ):
                if phrase not in parser.body_text.lower():
                    failures.append(
                        f"{route}: prerendered article is missing {phrase!r}"
                    )
        if route == "/validation":
            for phrase in (
                "three corpus layers",
                "the most useful result was a failure",
                "2026-08-20",
                "binary roundtrips",
                "validation is useful precisely because it is allowed to fail the project",
            ):
                if phrase not in parser.body_text.lower():
                    failures.append(
                        f"{route}: prerendered article is missing {phrase!r}"
                    )
        if not parser.h1.strip():
            failures.append(f"{route}: missing prerendered H1")
        if route in CONVERSION_PRESETS:
            expected_input, expected_output = CONVERSION_PRESETS[route]
            if parser.selected_options.get("input-format") != expected_input:
                failures.append(f"{route}: incorrect selected input format")
            if parser.selected_options.get("output-format") != expected_output:
                failures.append(f"{route}: incorrect selected output format")
        if route in ("/", "/tools") and "" in parser.image_sources:
            failures.append(f"{route}: contains an empty image source")
        if route == "/":
            for name in ("gfp-viewer", "hemoglobin-viewer"):
                if not any(
                    Path(urlparse(source).path).name.startswith(f"{name}-")
                    and (public_dir / urlparse(source).path.lstrip("/")).is_file()
                    for source in parser.image_sources
                ):
                    failures.append(f"/: missing the generated {name} image")
        if route == "/smiles-to-svg" and any(
            source.startswith("data:image/svg+xml") for source in parser.image_sources
        ):
            failures.append(
                "/smiles-to-svg: prerendered SVG data URL is unsafe for hydration"
            )
        if route in CARD_ICONS:
            for icon in CARD_ICONS[route]:
                if icon not in parser.card_icons:
                    failures.append(f"{route}: missing embedded card icon {icon}")

    for route, expected_title in PLACEHOLDER_PAGES.items():
        html_path = public_page_path(public_dir, route)
        if not html_path.exists():
            failures.append(f"missing generated placeholder page: {html_path}")
            continue

        parser = SeoParser()
        parser.feed(html_path.read_text(encoding="utf-8"))
        validate_shared_metadata(route, parser, failures)
        if parser.title.strip() != expected_title:
            failures.append(f"{route}: incorrect title {parser.title.strip()!r}")
        if len(parser.robots_values) != 1:
            failures.append(
                f"{route}: expected one robots tag, found {len(parser.robots_values)}"
            )
        if parser.robots != "noindex, follow":
            failures.append(f"{route}: placeholder must be noindex, follow")
        if not parser.h1.strip():
            failures.append(f"{route}: missing prerendered H1")

    known_routes = set(PAGES) | set(PLACEHOLDER_PAGES)
    for html_path in public_dir.glob("*.html"):
        if html_path.name in {"index.html", "404.html"}:
            continue
        route = f"/{html_path.stem}"
        if "-to-" in route and route not in known_routes:
            failures.append(f"unsupported conversion page was prerendered: {route}")

    for route_dir in public_dir.iterdir():
        if route_dir.is_dir() and (route_dir / "index.html").exists():
            failures.append(f"route was not flattened: {route_dir.name}")

    article_metadata = json.loads(ARTICLE_METADATA_PATH.read_text(encoding="utf-8"))
    validate_article_links(public_dir, article_metadata["articles"], failures)
    validate_feed(public_dir, failures)

    for static_name in (
        "robots.txt",
        "sitemap.xml",
        "feed.xml",
        "404.html",
        "_redirects",
        "_headers",
        INDEXNOW_KEY_FILE,
    ):
        if not (public_dir / static_name).exists():
            failures.append(f"missing deployed static file: {static_name}")

    validate_url_normalization(public_dir, failures)

    indexnow_key_path = public_dir / INDEXNOW_KEY_FILE
    if (
        indexnow_key_path.exists()
        and indexnow_key_path.read_text(encoding="utf-8").strip() != INDEXNOW_KEY
    ):
        failures.append(f"deployed IndexNow key is incorrect: {INDEXNOW_KEY_FILE}")

    if failures:
        raise SystemExit("SSG validation failed:\n- " + "\n- ".join(failures))
    page_count = len(PAGES) + len(PLACEHOLDER_PAGES)
    print(f"Validated {page_count} prerendered routes in {public_dir}")


if __name__ == "__main__":
    main()
