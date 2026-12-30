//! symbol table and lexical scope representation.

use crate::sema::sema_type::Type;
use std::collections::HashMap;

/// represents a variable or function or any value attatched to an identifier name
#[derive(Clone, Debug)]
pub struct Symbol {
    pub ty: Type,
    pub constant: bool,
    pub global: bool,
    pub name: String,
}

impl Symbol {
    /// creates a symbol with a type and mutability flag.
    pub fn new(name: &str, ty: Type, constant: bool, global: bool) -> Self {
        Self {
            ty,
            constant,
            global,
            name: name.to_string(),
        }
    }
}

#[derive(Default)]
pub enum ScopeKind {
    #[default]
    Normal,
    Function {
        return_ty: Type,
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
    /// creates a scope of the specified kind.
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
    /// creates a stack containing the global scope.
    pub fn new() -> Self {
        // insert global scope
        let stack: Vec<Scope> = vec![Scope::new(ScopeKind::Normal)];

        Self { stack }
    }

    /// pushes a new lexical scope.
    pub fn push(&mut self, kind: ScopeKind) {
        self.stack.push(Scope::new(kind));
    }

    /// pops the innermost lexical scope.
    pub fn pop(&mut self) {
        self.stack.pop();
    }

    /// defines a symbol in the innermost scope.
    pub fn define(&mut self, name: &str, symbol_idx: usize) {
        self.stack.last_mut().unwrap().define(name, symbol_idx);
    }

    /// looks up a symbol in the innermost scope.
    pub fn lookup_top_scope(&self, name: &str) -> Option<usize> {
        self.stack.last().unwrap().lookup(name)
    }

    /// looks up a symbol through all nested scopes.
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

    /// finds the nearest enclosing function return type.
    pub fn find_function_return_ty(&self) -> Option<Type> {
        for scope in self.stack.iter().rev() {
            if let ScopeKind::Function { return_ty } = &scope.kind {
                return Some(return_ty.clone());
            }
        }

        None
    }

    /// determines whether the stack is in global scope
    pub fn is_global(&self) -> bool {
        self.stack.len() == 1
    }
}
