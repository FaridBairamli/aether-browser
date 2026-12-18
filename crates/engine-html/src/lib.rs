use serde::{Deserialize, Serialize};

pub type NodeId = usize;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ElementData {
    pub tag: String,
    pub attrs: Vec<(String, String)>,
}

impl ElementData {
    pub fn attr(&self, name: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }

    pub fn id(&self) -> Option<&str> {
        self.attr("id")
    }

    pub fn classes(&self) -> Vec<&str> {
        self.attr("class")
            .map(|c| c.split_whitespace().collect())
            .unwrap_or_default()
    }

    pub fn has_class(&self, class: &str) -> bool {
        self.attr("class")
            .map(|c| c.split_whitespace().any(|item| item == class))
            .unwrap_or(false)
    }

    pub fn href(&self) -> Option<&str> {
        self.attr("href")
    }

    pub fn src(&self) -> Option<&str> {
        self.attr("src")
    }

    pub fn alt(&self) -> Option<&str> {
        self.attr("alt")
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum NodeKind {
    Document,
    Element(ElementData),
    Text(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Node {
    pub id: NodeId,
    pub parent: Option<NodeId>,
    pub children: Vec<NodeId>,
    pub kind: NodeKind,
}

impl Node {
    pub fn as_element(&self) -> Option<&ElementData> {
        match &self.kind {
            NodeKind::Element(e) => Some(e),
            _ => None,
        }
    }

    pub fn as_text(&self) -> Option<&str> {
        match &self.kind {
            NodeKind::Text(t) => Some(t.as_str()),
            _ => None,
        }
    }
}

/// Arena-allocated DOM tree for minimal heap overhead and low RAM usage.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Document {
    pub nodes: Vec<Node>,
    pub root: NodeId,
}

impl Document {
    pub fn new() -> Self {
        let root = Node {
            id: 0,
            parent: None,
            children: Vec::new(),
            kind: NodeKind::Document,
        };
        Self {
            nodes: vec![root],
            root: 0,
        }
    }

    pub fn add_node(&mut self, parent: NodeId, kind: NodeKind) -> NodeId {
        let id = self.nodes.len();
        self.nodes.push(Node {
            id,
            parent: Some(parent),
            children: Vec::new(),
            kind,
        });
        self.nodes[parent].children.push(id);
        id
    }

    pub fn get(&self, id: NodeId) -> &Node {
        &self.nodes[id]
    }

    pub fn find_first_tag(&self, tag: &str) -> Option<NodeId> {
        self.nodes.iter().find_map(|n| match &n.kind {
            NodeKind::Element(el) if el.tag == tag => Some(n.id),
            _ => None,
        })
    }

    pub fn body(&self) -> NodeId {
        self.find_first_tag("body")
            .or_else(|| self.find_first_tag("html"))
            .unwrap_or(self.root)
    }

    pub fn title(&self) -> Option<String> {
        let id = self.find_first_tag("title")?;
        let text = self.text_content(id);
        let trimmed = text.trim();
        if trimmed.is_empty() {
            None
        } else {
            Some(trimmed.to_string())
        }
    }

    pub fn text_content(&self, node_id: NodeId) -> String {
        let mut out = String::new();
        self.collect_text(node_id, &mut out);
        out
    }

    fn collect_text(&self, node_id: NodeId, out: &mut String) {
        match &self.nodes[node_id].kind {
            NodeKind::Text(t) => out.push_str(t),
            NodeKind::Document | NodeKind::Element(_) => {
                for &child in &self.nodes[node_id].children {
                    self.collect_text(child, out);
                }
            }
        }
    }

    pub fn inline_stylesheets(&self) -> Vec<String> {
        let mut sheets = Vec::new();
        for node in &self.nodes {
            if let NodeKind::Element(el) = &node.kind {
                if el.tag == "style" {
                    let css = self.text_content(node.id);
                    if !css.trim().is_empty() {
                        sheets.push(css);
                    }
                }
            }
        }
        sheets
    }

    pub fn external_stylesheet_hrefs(&self) -> Vec<String> {
        let mut hrefs = Vec::new();
        for node in &self.nodes {
            if let NodeKind::Element(el) = &node.kind {
                if el.tag == "link" {
                    let is_stylesheet = el
                        .attr("rel")
                        .map(|r| {
                            r.split_whitespace()
                                .any(|tok| tok.eq_ignore_ascii_case("stylesheet"))
                        })
                        .unwrap_or(false);
                    if is_stylesheet {
                        if let Some(href) = el.href() {
                            if !href.trim().is_empty() {
                                hrefs.push(href.trim().to_string());
                            }
                        }
                    }
                }
            }
        }
        hrefs
    }

    pub fn image_urls(&self) -> Vec<String> {
        let mut urls = Vec::new();
        for node in &self.nodes {
            if let NodeKind::Element(el) = &node.kind {
                if el.tag == "img" {
                    if let Some(src) = el.src() {
                        if !src.trim().is_empty() {
                            urls.push(src.trim().to_string());
                        }
                    }
                }
            }
        }
        urls
    }

    pub fn ancestors(&self, mut node_id: NodeId) -> Vec<NodeId> {
        let mut out = Vec::new();
        while let Some(parent) = self.nodes[node_id].parent {
            out.push(parent);
            node_id = parent;
        }
        out
    }

    /// Walk up ancestors to find the nearest enclosing `<a href="...">`.
    pub fn enclosing_link(&self, mut node_id: NodeId) -> Option<String> {
        loop {
            if let NodeKind::Element(el) = &self.nodes[node_id].kind {
                if el.tag == "a" {
                    if let Some(href) = el.href() {
                        return Some(href.to_string());
                    }
                }
            }
            match self.nodes[node_id].parent {
                Some(p) => node_id = p,
                None => return None,
            }
        }
    }
}

impl Default for Document {
    fn default() -> Self {
        Self::new()
    }
}

/// Parse an HTML5 document string into a compact arena DOM tree.
pub fn parse_html(input: &str) -> Document {
    let mut parser = HtmlParser::new(input);
    parser.parse();
    parser.doc
}

fn is_void_element(tag: &str) -> bool {
    matches!(
        tag,
        "area"
            | "base"
            | "br"
            | "col"
            | "embed"
            | "hr"
            | "img"
            | "input"
            | "link"
            | "meta"
            | "param"
            | "source"
            | "track"
            | "wbr"
    )
}

fn is_raw_text_element(tag: &str) -> bool {
    matches!(tag, "script" | "style" | "textarea" | "title")
}

struct HtmlParser<'a> {
    input: &'a str,
    bytes: &'a [u8],
    pos: usize,
    doc: Document,
    stack: Vec<NodeId>,
}

impl<'a> HtmlParser<'a> {
    fn new(input: &'a str) -> Self {
        let doc = Document::new();
        let root = doc.root;
        Self {
            input,
            bytes: input.as_bytes(),
            pos: 0,
            doc,
            stack: vec![root],
        }
    }

    fn current_parent(&self) -> NodeId {
        *self.stack.last().unwrap_or(&self.doc.root)
    }

    fn eof(&self) -> bool {
        self.pos >= self.bytes.len()
    }

    fn starts_with_ignore_ascii_case(&self, pat: &str) -> bool {
        let end = self.pos + pat.len();
        if end > self.bytes.len() {
            return false;
        }
        self.bytes[self.pos..end].eq_ignore_ascii_case(pat.as_bytes())
    }

    fn parse(&mut self) {
        while !self.eof() {
            if self.bytes[self.pos] == b'<' {
                if self.starts_with_ignore_ascii_case("<!--") {
                    self.consume_comment();
                } else if self.starts_with_ignore_ascii_case("<!")
                    || self.starts_with_ignore_ascii_case("<?")
                {
                    self.consume_bang_or_pi();
                } else if self.pos + 1 < self.bytes.len() && self.bytes[self.pos + 1] == b'/' {
                    self.consume_end_tag();
                } else if self.pos + 1 < self.bytes.len()
                    && self.bytes[self.pos + 1].is_ascii_alphabetic()
                {
                    self.consume_start_tag();
                } else {
                    // Literal '<' in text
                    self.pos += 1;
                    self.append_text("<");
                }
            } else {
                let start = self.pos;
                while !self.eof() && self.bytes[self.pos] != b'<' {
                    self.pos += 1;
                }
                let raw = &self.input[start..self.pos];
                let decoded = decode_entities(raw);
                self.append_text(&decoded);
            }
        }
    }

    fn append_text(&mut self, text: &str) {
        if text.is_empty() {
            return;
        }
        let parent = self.current_parent();
        if let Some(&last_child) = self.doc.nodes[parent].children.last() {
            if let NodeKind::Text(existing) = &mut self.doc.nodes[last_child].kind {
                existing.push_str(text);
                return;
            }
        }
        self.doc.add_node(parent, NodeKind::Text(text.to_string()));
    }

    fn consume_comment(&mut self) {
        self.pos += 4; // skip "<!--"
        if let Some(rel) = self.input[self.pos..].find("-->") {
            self.pos += rel + 3;
        } else {
            self.pos = self.bytes.len();
        }
    }

    fn consume_bang_or_pi(&mut self) {
        if let Some(rel) = self.input[self.pos..].find('>') {
            self.pos += rel + 1;
        } else {
            self.pos = self.bytes.len();
        }
    }

    fn consume_end_tag(&mut self) {
        self.pos += 2; // skip "</"
        let start = self.pos;
        while !self.eof()
            && !self.bytes[self.pos].is_ascii_whitespace()
            && self.bytes[self.pos] != b'>'
        {
            self.pos += 1;
        }
        let tag = self.input[start..self.pos].to_ascii_lowercase();
        while !self.eof() && self.bytes[self.pos] != b'>' {
            self.pos += 1;
        }
        if !self.eof() {
            self.pos += 1; // skip '>'
        }

        // Unwind stack to matching open tag if present.
        if let Some(idx) = self.stack.iter().rposition(|&nid| {
            matches!(&self.doc.nodes[nid].kind, NodeKind::Element(e) if e.tag == tag)
        }) {
            self.stack.truncate(idx);
        }
    }

    fn consume_start_tag(&mut self) {
        self.pos += 1; // skip '<'
        let tag_start = self.pos;
        while !self.eof()
            && !self.bytes[self.pos].is_ascii_whitespace()
            && self.bytes[self.pos] != b'>'
            && self.bytes[self.pos] != b'/'
        {
            self.pos += 1;
        }
        let tag = self.input[tag_start..self.pos].to_ascii_lowercase();
        let mut attrs = Vec::new();
        let mut self_closing = false;

        loop {
            self.skip_whitespace();
            if self.eof() {
                break;
            }
            if self.bytes[self.pos] == b'>' {
                self.pos += 1;
                break;
            }
            if self.bytes[self.pos] == b'/' {
                self.pos += 1;
                self_closing = true;
                if !self.eof() && self.bytes[self.pos] == b'>' {
                    self.pos += 1;
                }
                break;
            }

            // Parse attribute name
            let name_start = self.pos;
            while !self.eof()
                && !self.bytes[self.pos].is_ascii_whitespace()
                && self.bytes[self.pos] != b'='
                && self.bytes[self.pos] != b'>'
                && self.bytes[self.pos] != b'/'
            {
                self.pos += 1;
            }
            if self.pos == name_start {
                self.pos += 1;
                continue;
            }
            let attr_name = self.input[name_start..self.pos].to_ascii_lowercase();
            self.skip_whitespace();

            let attr_val = if !self.eof() && self.bytes[self.pos] == b'=' {
                self.pos += 1;
                self.skip_whitespace();
                self.consume_attr_value()
            } else {
                String::new()
            };
            attrs.push((attr_name, decode_entities(&attr_val)));
        }

        // Auto-close implicit <p> or <li> siblings for cleaner trees.
        if matches!(tag.as_str(), "p" | "div" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "ul" | "ol" | "section" | "article" | "header" | "footer") {
            if let Some(&top) = self.stack.last() {
                if matches!(&self.doc.nodes[top].kind, NodeKind::Element(e) if e.tag == "p") {
                    self.stack.pop();
                }
            }
        }
        if tag == "li" {
            if let Some(&top) = self.stack.last() {
                if matches!(&self.doc.nodes[top].kind, NodeKind::Element(e) if e.tag == "li") {
                    self.stack.pop();
                }
            }
        }

        let parent = self.current_parent();
        let node_id = self
            .doc
            .add_node(parent, NodeKind::Element(ElementData { tag: tag.clone(), attrs }));

        if !self_closing && !is_void_element(&tag) {
            if is_raw_text_element(&tag) {
                self.consume_raw_text(&tag, node_id);
            } else {
                self.stack.push(node_id);
            }
        }
    }

    fn consume_raw_text(&mut self, tag: &str, node_id: NodeId) {
        let close_pat = format!("</{tag}");
        let pat_bytes = close_pat.as_bytes();
        let start = self.pos;
        let mut end = self.bytes.len();
        let mut scan = self.pos;
        while scan + pat_bytes.len() <= self.bytes.len() {
            if self.bytes[scan..scan + pat_bytes.len()].eq_ignore_ascii_case(pat_bytes) {
                end = scan;
                break;
            }
            scan += 1;
        }
        let content = &self.input[start..end];
        if !content.is_empty() {
            let text = if tag == "title" || tag == "textarea" {
                decode_entities(content)
            } else {
                content.to_string()
            };
            self.doc.add_node(node_id, NodeKind::Text(text));
        }
        self.pos = end;
        if !self.eof() {
            if let Some(gt) = self.input[self.pos..].find('>') {
                self.pos += gt + 1;
            } else {
                self.pos = self.bytes.len();
            }
        }
    }

    fn consume_attr_value(&mut self) -> String {
        if self.eof() {
            return String::new();
        }
        let quote = self.bytes[self.pos];
        if quote == b'"' || quote == b'\'' {
            self.pos += 1;
            let start = self.pos;
            while !self.eof() && self.bytes[self.pos] != quote {
                self.pos += 1;
            }
            let val = self.input[start..self.pos].to_string();
            if !self.eof() {
                self.pos += 1;
            }
            val
        } else {
            let start = self.pos;
            while !self.eof()
                && !self.bytes[self.pos].is_ascii_whitespace()
                && self.bytes[self.pos] != b'>'
            {
                self.pos += 1;
            }
            self.input[start..self.pos].to_string()
        }
    }

    fn skip_whitespace(&mut self) {
        while !self.eof() && self.bytes[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
    }
}

pub fn decode_entities(input: &str) -> String {
    if !input.contains('&') {
        return input.to_string();
    }
    let mut out = String::with_capacity(input.len());
    let mut chars = input.char_indices().peekable();
    while let Some((i, ch)) = chars.next() {
        if ch == '&' {
            let rest = &input[i + 1..];
            if let Some(semi) = rest.find(';') {
                if semi <= 12 {
                    let entity = &rest[..semi];
                    if let Some(decoded) = decode_single_entity(entity) {
                        out.push_str(&decoded);
                        let target = i + 1 + semi;
                        while let Some(&(idx, _)) = chars.peek() {
                            chars.next();
                            if idx == target {
                                break;
                            }
                        }
                        continue;
                    }
                }
            }
        }
        out.push(ch);
    }
    out
}

fn decode_single_entity(entity: &str) -> Option<String> {
    match entity {
        "amp" => Some("&".to_string()),
        "lt" => Some("<".to_string()),
        "gt" => Some(">".to_string()),
        "quot" => Some("\"".to_string()),
        "apos" => Some("'".to_string()),
        "nbsp" => Some(" ".to_string()),
        "mdash" => Some("—".to_string()),
        "ndash" => Some("–".to_string()),
        "copy" => Some("©".to_string()),
        "reg" => Some("®".to_string()),
        "trade" => Some("™".to_string()),
        "hellip" => Some("…".to_string()),
        "bull" => Some("•".to_string()),
        "middot" => Some("·".to_string()),
        "rarr" => Some("→".to_string()),
        "larr" => Some("←".to_string()),
        "laquo" => Some("«".to_string()),
        "raquo" => Some("»".to_string()),
        "lsquo" => Some("‘".to_string()),
        "rsquo" => Some("’".to_string()),
        "ldquo" => Some("“".to_string()),
        "rdquo" => Some("”".to_string()),
        _ if entity.starts_with("#x") || entity.starts_with("#X") => {
            u32::from_str_radix(&entity[2..], 16)
                .ok()
                .and_then(char::from_u32)
                .map(|c| c.to_string())
        }
        _ if entity.starts_with('#') => entity[1..]
            .parse::<u32>()
            .ok()
            .and_then(char::from_u32)
            .map(|c| c.to_string()),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_document_and_extracts_metadata() {
        let html = r#"
            <!DOCTYPE html>
            <html>
              <head>
                <title>Samarium &amp; Rust</title>
                <link rel="stylesheet" href="/app.css">
                <style>body { color: #222; }</style>
              </head>
              <body>
                <div id="main" class="card primary">
                  <h1>Hello&#32;World</h1>
                  <p>Visit <a href="https://example.com">Example</a><br>Now!</p>
                </div>
              </body>
            </html>
        "#;
        let doc = parse_html(html);
        assert_eq!(doc.title().as_deref(), Some("Samarium & Rust"));
        assert_eq!(doc.external_stylesheet_hrefs(), vec!["/app.css"]);
        assert_eq!(doc.inline_stylesheets().len(), 1);
        let a_id = doc.find_first_tag("a").unwrap();
        assert_eq!(
            doc.enclosing_link(a_id).as_deref(),
            Some("https://example.com")
        );
    }

    #[test]
    fn handles_utf8_in_raw_text_elements() {
        let html = "<html><head><title>Azərbaycan · Rust</title><script>var s = 'ıə·🚀';</script><style>/* ·ıə */ body { color: #111; }</style></head><body><p>Salam dünya!</p></body></html>";
        let doc = parse_html(html);
        assert_eq!(doc.title().as_deref(), Some("Azərbaycan · Rust"));
        assert_eq!(doc.inline_stylesheets().len(), 1);
    }
}
