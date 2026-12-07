use std::collections::hash_set::Iter;
use std::collections::{HashMap, HashSet, VecDeque};
#[cfg(not(feature = "config"))]
use std::fs;

use proc_macro2::{Ident, Span};
use syn::DeriveInput;
#[cfg(not(all(feature = "_unreachable", feature = "config")))]
use syn::spanned::Spanned;

use crate::BuiltTokens;
#[cfg(not(feature = "config"))]
use crate::config::config_path;
use crate::config::{Config, EscaperGroup, OptimizedRenderer, read_config};

#[cfg(all(feature = "built-in-escapers", not(feature = "_oxiplate")))]
compile_error!(
    "The `built-in-escapers` feature only works when using the `oxiplate` library rather than \
     `oxiplate-derive` directly."
);

/// Build a `Config` from Oxiplate's defaults
/// and the user-defined `/oxiplate.toml`.
pub(crate) fn build_config(input: &DeriveInput) -> Result<Config, (syn::Error, OptimizedRenderer)> {
    #[cfg(not(feature = "config"))]
    if fs::exists(config_path()).unwrap_or(false) {
        return Err((
            syn::Error::new(
                input.span(),
                r#"`/oxiplate.toml` exists, but the "config" feature is turned off. Either delete/rename `/oxiplate.toml`, or turn the "config" feature on."#,
            ),
            OptimizedRenderer::unoptimized(),
        ));
    }

    #[cfg(not(feature = "built-in-escapers"))]
    let config = read_config();

    #[cfg(feature = "built-in-escapers")]
    let config = read_config_and_add_built_in_escapers();

    let config = config.map_err(|err| (err, OptimizedRenderer::unoptimized()))?;

    #[cfg(not(feature = "_unreachable"))]
    if let Some(ref fallback_escaper_group) = config.fallback_escaper_group {
        if fallback_escaper_group != "raw"
            && !config
                .escaper_groups
                .contains_key(fallback_escaper_group.as_str())
        {
            return Err((
                syn::Error::new(
                    input.span(),
                    format!(
                        "The `fallback_escaper_group` that was provided \
                         (`{fallback_escaper_group}`) does not match any of the `escaper_groups` \
                         specified in `/oxiplate.toml`. Fix `fallback_escaper_group` or add the \
                         missing group to `escaper_groups`."
                    ),
                ),
                config.optimized_renderer,
            ));
        }
    }

    #[cfg(feature = "_unreachable")]
    let _ = input;

    Ok(config)
}

/// Build a `Config` from the user-defined `/oxiplate.toml`
/// and add all built-in escapers that have not been overridden.
#[cfg(feature = "built-in-escapers")]
fn read_config_and_add_built_in_escapers() -> Result<Config, syn::Error> {
    let mut config = read_config()?;

    // Add built-in escapers to the user-defined escapers
    let built_in_escapers = [
        ("html", "::oxiplate::escapers::html::HtmlEscaper"),
        ("json", "::oxiplate::escapers::json::JsonEscaper"),
        ("md", "::oxiplate::escapers::markdown::MarkdownEscaper"),
        ("xml", "::oxiplate::escapers::xml::XmlEscaper"),
    ];
    for (name, path) in built_in_escapers {
        if config.escaper_groups.contains_key(name) {
            continue;
        }

        config.escaper_groups.insert(
            name.to_string(),
            EscaperGroup {
                escaper: path.to_string(),
            },
        );
    }

    Ok(config)
}

/// Fields on the template's data structure available for usage within templates.
pub(crate) struct Fields {
    /// Currently active field names.
    active: HashSet<String>,
}

impl Fields {
    /// Helper function to build fields for a test.
    #[cfg(test)]
    pub fn new_for_test() -> Self {
        Self {
            active: HashSet::new(),
        }
    }

    /// Whether the provided variable name exists as a local variable.
    #[must_use]
    pub fn contains(&self, var: &str) -> bool {
        self.active.contains(var.trim_start_matches("r#"))
    }

    pub fn iter(&self) -> Iter<'_, String> {
        self.active.iter()
    }
}

impl From<Vec<String>> for Fields {
    fn from(value: Vec<String>) -> Self {
        Fields {
            active: value
                .iter()
                .map(|field| field.trim_start_matches("r#").to_owned())
                .collect::<HashSet<String>>(),
        }
    }
}

/// Local variables available for usage within templates.
pub(crate) struct LocalVariables {
    /// Currently active variables.
    active: HashSet<String>,

    /// Groups of variables added in each statement/branch.
    stack: Vec<Vec<String>>,
}

impl LocalVariables {
    /// Create a new instance of local variables.
    pub fn new() -> Self {
        Self {
            active: HashSet::new(),
            stack: vec![vec![]],
        }
    }

    /// Whether the provided variable name exists as a local variable.
    #[must_use]
    pub fn contains(&self, var: &str) -> bool {
        self.active.contains(var)
    }

    /// Add one or more variables to the current stack.
    pub fn add(&mut self, vars: HashSet<String>) {
        let existing: Vec<String> = vars
            .difference(&self.active)
            .collect::<HashSet<&String>>()
            .into_iter()
            .map(ToOwned::to_owned)
            .collect();
        let Some(stack) = self.stack.last_mut() else {
            unreachable!("Attempted to add variable to stack, but no stack present");
        };
        for var in existing {
            stack.push(var);
        }
        self.active.extend(vars);
    }

    /// Push a stack for a new statement or branch.
    pub fn push_stack(&mut self) {
        self.stack.push(vec![]);
    }

    /// Pop the latest stack of variables
    /// and remove all variables added in it.
    pub fn pop_stack(&mut self) {
        let Some(vars) = self.stack.pop() else {
            unreachable!("Attempted to pop stack, but no stack remained");
        };

        for var in vars {
            self.active.remove(&var);
        }
    }
}

/// Macro state containing the configuration and any local variables.
pub(crate) struct State<'a> {
    /// Storage for local variable names when building tokens.
    pub(crate) local_variables: LocalVariables,
    pub(crate) fields: Fields,
    pub(crate) config: Config,
    pub(crate) inferred_escaper_group: Option<(String, EscaperGroup)>,

    /// Default escaper group for a template.
    /// Overrides any inferred escaping group that's already set.
    pub(crate) default_escaper_group: Option<(String, EscaperGroup)>,

    /// Flag to track when setting the default escaper group fails.
    /// Because this can change which escapers are available,
    /// it can result in a different error for every writ that escapes values.
    /// This allows for reducing it to a single error per template.
    pub(crate) failed_to_set_default_escaper_group: bool,

    /// Block to output contents for.
    /// If `None`, all content will be output.
    block_to_output: Option<Ident>,

    /// Whether the block to output exists at all in the template.
    /// Will produce a compile error if it does not.
    block_to_output_status: BlockToOutputStatus,

    /// Current block stack.
    /// Deepest block at end.
    current_block: Vec<Ident>,

    pub(crate) blocks: &'a VecDeque<&'a HashMap<&'a str, (BuiltTokens, Option<BuiltTokens>)>>,
    pub(crate) has_content: bool,

    /// Flag to track when statements are inside of a filter block.
    /// Makes it possible to skip escaping on writs
    /// until after the whole block is built.
    pub(crate) in_filter_block: bool,

    /// Stack of scopes (own or shared).
    /// Top-level (own) scope is assumed when stack is empty.
    scope_stack: Vec<Scope>,
}

#[cfg(test)]
impl<'a> State<'a> {
    pub fn new_for_test() -> Self {
        const BLOCKS: &'static VecDeque<
            &'static HashMap<&'static str, (BuiltTokens, Option<BuiltTokens>)>,
        > = &VecDeque::new();
        Self {
            local_variables: LocalVariables::new(),
            fields: Fields::new_for_test(),
            config: Config::default(),
            inferred_escaper_group: None,
            default_escaper_group: None,
            failed_to_set_default_escaper_group: false,
            blocks: &BLOCKS,
            block_to_output: None,
            block_to_output_status: BlockToOutputStatus::Found,
            current_block: Vec::new(),
            has_content: false,
            in_filter_block: false,
            scope_stack: Vec::new(),
        }
    }
}

impl<'a> State<'a> {
    /// Build a new [`State`].
    pub(crate) fn new(
        fields: Fields,
        config: Config,
        blocks: &'a VecDeque<&'a HashMap<&'a str, (BuiltTokens, Option<BuiltTokens>)>>,
    ) -> Self {
        Self {
            local_variables: LocalVariables::new(),
            fields,
            inferred_escaper_group: None,
            default_escaper_group: None,
            failed_to_set_default_escaper_group: false,
            config,
            block_to_output: None,
            block_to_output_status: BlockToOutputStatus::Found,
            current_block: Vec::new(),
            blocks,
            has_content: false,
            in_filter_block: false,
            scope_stack: Vec::new(),
        }
    }

    /// Define which block should be output.
    pub(crate) fn set_block_to_output(&mut self, block_to_output: Ident) {
        self.block_to_output_status = if block_to_output == "oxiplate_hide_content" {
            BlockToOutputStatus::Found
        } else {
            BlockToOutputStatus::Missing(block_to_output.span())
        };

        self.block_to_output = Some(block_to_output);
    }

    /// Get which block should be output.
    pub(crate) fn block_to_output(&self) -> Option<&Ident> {
        self.block_to_output.as_ref()
    }

    /// Whether content should currently be output in the template.
    #[must_use]
    pub(crate) fn should_output(&self) -> bool {
        self.block_to_output.is_none() || self.block_to_output.as_ref() == self.current_block.last()
    }

    /// Merge block to output status from an extended/included template.
    pub(crate) fn merge_block_to_output_status(&mut self, new_status: BlockToOutputStatus) {
        if matches!(
            (&self.block_to_output_status, &new_status),
            (BlockToOutputStatus::Missing(_), BlockToOutputStatus::Found)
        ) {
            self.block_to_output_status = new_status;
        }
    }

    /// Whether the block to output actually exists in the template.
    #[must_use]
    pub(crate) fn block_to_output_status(&self) -> BlockToOutputStatus {
        self.block_to_output_status.clone()
    }

    /// Push a block onto the current block stack.
    /// [`Self::pop_current_block()`] must be called
    /// after exiting the block.
    pub(crate) fn push_current_block(&mut self, new_block: Ident) {
        // If the current block is the one that should be output,
        // push that block name again
        // instead of the new block,
        // so nested blocks are aware
        // they should be output.
        if let Some(ref block_to_output) = self.block_to_output {
            if let Some(current_block) = self.current_block.last() {
                if block_to_output == current_block {
                    self.current_block.push(current_block.clone());
                    return;
                }
            }

            if *block_to_output == new_block {
                self.block_to_output_status = BlockToOutputStatus::Found;
            }
        }

        self.current_block.push(new_block);
    }

    /// Pop a block originally pushed via [`Self::push_current_block()`].
    pub(crate) fn pop_current_block(&mut self) {
        self.current_block.pop();
    }

    /// Whether the template is in its own scope,
    /// or shares it with other templates.
    /// If the stack is empty
    /// (default for fresh state),
    /// [`Scope::Own`] is assumed.
    pub(crate) fn scope(&self) -> &Scope {
        self.scope_stack.last().unwrap_or(&Scope::Own)
    }

    /// Set the current scope for this template.
    /// Must call [`Self::pop_scope()`] after exiting the scope.
    pub(crate) fn push_scope(&mut self, scope: Scope) {
        self.scope_stack.push(scope);
    }

    /// Pops the last scope added with [`Self::push_scope()`].
    pub(crate) fn pop_scope(&mut self) {
        let _ = self.scope_stack.pop();
    }
}

/// Flag to keep track of
/// whether the block to output
/// is present in the template.
#[derive(Clone)]
pub(crate) enum BlockToOutputStatus {
    /// Block not (yet) found.
    Missing(Span),

    /// Block has been found.
    Found,
}

/// Whether the template is in a scope of its own
/// or shares it with one or more other templates.
#[derive(Clone)]
pub(crate) enum Scope {
    /// Scope is not shared with other templates.
    /// Can set variables without wrapping in `{` and `}`.
    Own,

    /// Scope is shared with other templates.
    /// Must wrap statements with `{` and `}`
    /// to allow for variable shadowing
    /// and prevent scope leakage.
    Shared,
}

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
mod tests {
    use std::collections::HashSet;

    #[test]
    #[should_panic = "entered unreachable code: Attempted to add variable to stack, but no stack \
                      present"]
    fn local_variables_add_to_empty_stack() {
        super::LocalVariables {
            active: HashSet::new(),
            stack: vec![],
        }
        .add(HashSet::new());
    }

    #[test]
    #[should_panic = "entered unreachable code: Attempted to pop stack, but no stack remained"]
    fn local_variables_pop_empty_stack() {
        super::LocalVariables {
            active: HashSet::new(),
            stack: vec![],
        }
        .pop_stack();
    }
}
