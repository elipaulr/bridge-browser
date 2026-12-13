use std::collections::BTreeMap;

pub type NodeId = usize;

#[derive(Clone, Debug, PartialEq)]
pub enum NodeKind {
    Document,
    Element {
        tag: String,
        attrs: BTreeMap<String, String>,
    },
    Text(String),
}

#[derive(Clone, Debug)]
pub struct Node {
    pub kind: NodeKind,
    pub parent: Option<NodeId>,
    pub children: Vec<NodeId>,
}

#[derive(Clone, Debug)]
pub struct Document {
    pub nodes: Vec<Node>,
}

impl Default for Document {
    fn default() -> Self {
        Self {
            nodes: vec![Node {
                kind: NodeKind::Document,
                parent: None,
                children: vec![],
            }],
        }
    }
}

impl Document {
    pub fn append(&mut self, parent: NodeId, kind: NodeKind) -> NodeId {
        let id = self.nodes.len();
        self.nodes.push(Node {
            kind,
            parent: Some(parent),
            children: vec![],
        });
        self.nodes[parent].children.push(id);
        id
    }
    pub fn tag(&self, id: NodeId) -> Option<&str> {
        match &self.nodes[id].kind {
            NodeKind::Element { tag, .. } => Some(tag),
            _ => None,
        }
    }
    pub fn attr(&self, id: NodeId, name: &str) -> Option<&str> {
        match &self.nodes[id].kind {
            NodeKind::Element { attrs, .. } => attrs.get(name).map(String::as_str),
            _ => None,
        }
    }
    pub fn elements(&self, tag: &str) -> Vec<NodeId> {
        (0..self.nodes.len())
            .filter(|&id| self.tag(id) == Some(tag))
            .collect()
    }
    pub fn text_content(&self, id: NodeId) -> String {
        let mut out = String::new();
        let mut stack = vec![id];
        while let Some(id) = stack.pop() {
            if let NodeKind::Text(text) = &self.nodes[id].kind {
                out.push_str(text);
            }
            stack.extend(self.nodes[id].children.iter().rev());
        }
        out
    }
    pub fn set_attribute(&mut self, id: NodeId, name: &str, value: &str) -> bool {
        if let Some(Node {
            kind: NodeKind::Element { attrs, .. },
            ..
        }) = self.nodes.get_mut(id)
        {
            attrs.insert(name.to_ascii_lowercase(), value.into());
            true
        } else {
            false
        }
    }
    pub fn reparent(&mut self, id: NodeId, parent: NodeId) -> Result<(), &'static str> {
        if id == 0 || id >= self.nodes.len() || parent >= self.nodes.len() {
            return Err("invalid node");
        }
        let mut ancestor = Some(parent);
        while let Some(p) = ancestor {
            if p == id {
                return Err("cycle");
            }
            ancestor = self.nodes[p].parent;
        }
        if let Some(old) = self.nodes[id].parent {
            self.nodes[old].children.retain(|&n| n != id);
        }
        self.nodes[id].parent = Some(parent);
        self.nodes[parent].children.push(id);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_cycles() {
        let mut d = Document::default();
        let a = d.append(0, NodeKind::Text("a".into()));
        let b = d.append(a, NodeKind::Text("b".into()));
        assert_eq!(d.reparent(a, b), Err("cycle"));
        assert_eq!(d.text_content(0), "ab");
    }
}
