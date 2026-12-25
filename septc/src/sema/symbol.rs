use crate::sema::sema_type::Type;
use std::collections::HashMap;

/// represents a variable or function or any value attatched to an identifier name
#[derive(Clone, Debug)]
pub struct Symbol {
    pub type_: Type,
    pub constant: bool,
}

impl Symbol {
    pub fn new(type_: Type, constant: bool) -> Self {
        Self { type_, constant }
    }
}

#[derive(Default)]
pub enum ScopeKind {
    #[default]
    Normal,
    Function {
        ret_type: Type,
    },
}

/// represents one "block" of variables.
#[derive(Default)]
pub struct Scope {
    /// doesn't own the symbol, uses a "pointer" to the symbol on the symbol table, which
    /// in reality is an index
    map: HashMap<String, usize>,

    /// is the current scope pushed from a function or not
    pub kind: ScopeKind,
}

impl Scope {
    pub fn new(kind: ScopeKind) -> Self {
        Self {
            map: HashMap::new(),
            kind,
        }
    }

    /// lookups a variable/symbol, returns the index on the symbol table
    pub fn lookup(&self, name: &str) -> Option<usize> {
        self.map.get(name).copied()
    }

    /// defines a variable/symbol
    pub fn define(&mut self, name: &str, symbol_idx: usize) {
        self.map.entry(name.to_string()).or_insert(symbol_idx);
    }
}

/// represents the stack of the runtime, of all the variables defined
#[derive(Default)]
pub struct ScopeStack {
    // bottom Scope is the global scope. must contain at least 1 value.
    stack: Vec<Scope>,
}

impl ScopeStack {
    pub fn new() -> Self {
        // insert global scope
        let stack: Vec<Scope> = vec![Scope::new(ScopeKind::Normal)];

        Self { stack }
    }

    /// create a new scope when entering a new block
    pub fn push(&mut self, kind: ScopeKind) {
        self.stack.push(Scope::new(kind));
    }

    /// deletes the top-most scope when exiting a block
    pub fn pop(&mut self) {
        self.stack.pop();
    }

    /// defines a symbol in the current (top-most) scope.
    pub fn define(&mut self, name: &str, symbol_idx: usize) {
        self.stack.last_mut().unwrap().define(name, symbol_idx);
    }

    /// looks up a variable in the top-most (current) scope
    pub fn lookup_top_scope(&self, name: &str) -> Option<usize> {
        self.stack.last().unwrap().lookup(name)
    }

    /// looks up a variable in the entire scope stack, starting from the current to the outer-most,
    /// since local variables shadow more global ones. returns the index on the symbol table.
    pub fn lookup_all_scopes(&self, name: &str) -> Option<usize> {
        for scope in self.stack.iter().rev() {
            match scope.lookup(name) {
                Some(s) => {
                    return Some(s);
                }
                None => {
                    continue;
                }
            }
        }

        None
    }

    /// returns the return type of the first function scope found from top down
    pub fn find_func_scope_ret_type(&self) -> Option<Type> {
        for scope in self.stack.iter().rev() {
            if let ScopeKind::Function { ret_type } = &scope.kind {
                return Some(ret_type.clone());
            }
        }

        None
    }
}
