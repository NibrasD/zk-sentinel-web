use crate::lexer::Span;

#[derive(Debug, Clone)]
pub struct CircomFile {
    pub templates: Vec<TemplateDef>,
    pub main_component: Option<ComponentDef>,
}

#[derive(Debug, Clone)]
pub struct TemplateDef {
    pub name: String,
    pub signals: Vec<SignalDecl>,
    pub statements: Vec<Statement>,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct SignalDecl {
    pub name: String,
    pub kind: SignalKind,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub enum SignalKind {
    Input,
    Output,
    Intermediate,
}

#[derive(Debug, Clone)]
pub enum Statement {
    Constraint(ConstraintStmt),
    AssignConstraint(AssignConstraintStmt),
    Assign(AssignStmt),
    Assert(AssertStmt),
}

#[derive(Debug, Clone)]
pub struct ConstraintStmt {
    pub left: Expression,
    pub right: Expression,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct AssignConstraintStmt {
    pub left: Expression,
    pub right: Expression,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct AssignStmt {
    pub left: Expression,
    pub right: Expression,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct AssertStmt {
    pub condition: Expression,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub enum Expression {
    Literal(String, Span),
    Identifier(String, Span),
    BinOp(Box<Expression>, BinOp, Box<Expression>, Span),
    UnaryOp(UnaryOp, Box<Expression>, Span),
}

#[derive(Debug, Clone, PartialEq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Pow,
    IntDiv,
    Mod,
    Eq,
}

#[derive(Debug, Clone, PartialEq)]
pub enum UnaryOp {
    Neg,
}

#[derive(Debug, Clone)]
pub struct ComponentDef {
    pub name: String,
    pub template_name: String,
    pub span: Span,
}
