// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The software beside Gasho: the agents, Git and the GitHub CLI, which the gasho-daemon of each machine installs
//! (`setup.*`, 4rtofl/Gasho.Epic#2163). What the person asks for before a gasho-daemon runs waits here for it.

use std::collections::HashSet;

use crate::state::{ANTIGRAVITY, CLAUDE, CODEX, QWEN, SetupTool};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Product {
    Claude,
    Codex,
    Antigravity,
    Qwen,
    Git,
    GitHub,
}

/// What the maker's terms are called: a text of ours, or the name of a license.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Term {
    Text(&'static str),
    License(&'static str),
}

impl Product {
    pub const ALL: [Self; 6] = [
        Self::Claude,
        Self::Codex,
        Self::Antigravity,
        Self::Qwen,
        Self::Git,
        Self::GitHub,
    ];

    /// What gasho-daemon calls it.
    pub const fn id(self) -> &'static str {
        match self {
            Self::Claude => CLAUDE,
            Self::Codex => CODEX,
            Self::Antigravity => ANTIGRAVITY,
            Self::Qwen => QWEN,
            Self::Git => "git",
            Self::GitHub => "gh",
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Claude => "Claude Code",
            Self::Codex => "Codex",
            Self::Antigravity => "Antigravity",
            Self::Qwen => "Qwen Code",
            Self::Git => "Git",
            Self::GitHub => "GitHub CLI",
        }
    }

    pub const fn maker(self) -> &'static str {
        match self {
            Self::Claude => "Anthropic",
            Self::Codex => "OpenAI",
            Self::Antigravity => "Google",
            Self::Qwen => "Qwen",
            Self::Git => "Git",
            Self::GitHub => "GitHub",
        }
    }

    pub const fn is_agent(self) -> bool {
        !matches!(self, Self::Git | Self::GitHub)
    }

    /// What the person agrees to before it is installed.
    pub const fn terms(self) -> &'static [(Term, &'static str)] {
        const USE: Term = Term::Text("setup-terms-use");
        match self {
            Self::Claude => &[
                (
                    Term::Text("setup-terms-commercial"),
                    "https://www.anthropic.com/legal/commercial-terms",
                ),
                (
                    Term::Text("setup-terms-consumer"),
                    "https://www.anthropic.com/legal/consumer-terms",
                ),
            ],
            Self::Codex => &[
                (USE, "https://openai.com/policies/row-terms-of-use/"),
                (
                    Term::License("Apache License 2.0"),
                    "https://github.com/openai/codex/blob/main/LICENSE",
                ),
            ],
            Self::Antigravity => &[(USE, "https://antigravity.google/terms")],
            Self::Qwen => &[
                (USE, "https://qwen.ai/termsservice"),
                (
                    Term::License("Apache License 2.0"),
                    "https://github.com/QwenLM/qwen-code/blob/main/LICENSE",
                ),
            ],
            Self::Git => &[(
                Term::License("GNU General Public License v2"),
                "https://github.com/git/git/blob/master/COPYING",
            )],
            Self::GitHub => &[
                (
                    USE,
                    "https://docs.github.com/en/site-policy/github-terms/github-terms-of-service",
                ),
                (
                    Term::License("MIT License"),
                    "https://github.com/cli/cli/blob/trunk/LICENSE",
                ),
            ],
        }
    }
}

/// How far a product is on a machine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum At {
    /// Not there, or its gasho-daemon has not told yet.
    Missing,
    Waiting,
    Running,
    /// With why.
    Failed(String),
    /// The person runs this command on the machine first.
    Manual(String),
    /// There, and not logged in to (Git: without a name and an address).
    Login,
    Done,
}

/// What the card of a product shows of all the machines together.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Card {
    Failed,
    Login,
    Missing,
    Running,
    Waiting,
    Done,
}

/// That the person agreed to a product's terms, on the screen that shows them: nothing is installed without it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Agreed {
    product: Product,
    machines: Vec<u64>,
}

/// The terms of a product, to be agreed to before it goes on these machines.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Terms {
    pub product: Product,
    pub machines: Vec<u64>,
}

impl Terms {
    /// The person agreed.
    pub fn agree(self) -> Agreed {
        Agreed {
            product: self.product,
            machines: self.machines,
        }
    }
}

#[derive(Debug, Clone)]
struct Machine {
    id: u64,
    name: String,
    /// As its gasho-daemon told them.
    tools: Vec<SetupTool>,
    /// It has told them on this connection.
    told: bool,
    /// Agreed to, and not asked of its gasho-daemon yet.
    wanted: HashSet<Product>,
    /// Asked of it, and not answered yet.
    asked: HashSet<Product>,
    /// What it refused, with why.
    refused: Vec<(Product, String)>,
}

impl Machine {
    fn new(id: u64, name: &str) -> Self {
        Self {
            id,
            name: name.to_owned(),
            tools: Vec::new(),
            told: false,
            wanted: HashSet::new(),
            asked: HashSet::new(),
            refused: Vec::new(),
        }
    }

    fn tool(&self, product: Product) -> Option<&SetupTool> {
        self.tools.iter().find(|tool| tool.id == product.id())
    }

    fn at(&self, product: Product) -> At {
        let tool = self.tool(product);
        if let Some(tool) = tool.filter(|tool| tool.installed) {
            let has_login = match product {
                Product::Git => (tool.identity.as_ref()).is_some_and(|git| git.name.is_some() && git.email.is_some()),
                // "unknown" is what cannot be told: it is not the person's to see to.
                _ => tool.login.as_deref() != Some("loginRequired"),
            };
            return if has_login { At::Done } else { At::Login };
        }
        if self.wanted.contains(&product) || self.asked.contains(&product) {
            return At::Waiting;
        }
        if let Some(command) = tool.and_then(|tool| tool.manual_command.as_ref()) {
            return At::Manual(command.clone());
        }
        if let Some(install) = tool.and_then(|tool| tool.install.as_ref()) {
            match install.state.as_str() {
                "failed" => return At::Failed(install.error.clone().unwrap_or_default()),
                "waiting" => return At::Waiting,
                _ => return At::Running,
            }
        }
        if let Some((_, why)) = self.refused.iter().find(|(refused, _)| *refused == product) {
            return At::Failed(why.clone());
        }
        At::Missing
    }
}

/// The software on the machines that take a gasho-daemon.
#[derive(Debug, Clone, Default)]
pub struct Software {
    machines: Vec<Machine>,
}

impl Software {
    pub fn new<'a>(machines: impl IntoIterator<Item = (u64, &'a str)>) -> Self {
        Self {
            machines: (machines.into_iter())
                .map(|(id, name)| Machine::new(id, name))
                .collect(),
        }
    }

    /// The machines are `machines` now: what is known of those that stay is kept.
    pub fn follow<'a>(&mut self, machines: impl IntoIterator<Item = (u64, &'a str)>) {
        let mut before = std::mem::take(&mut self.machines);
        for (id, name) in machines {
            let known = before.iter().position(|machine| machine.id == id);
            let mut machine = known.map_or_else(|| Machine::new(id, name), |at| before.swap_remove(at));
            name.clone_into(&mut machine.name);
            self.machines.push(machine);
        }
    }

    /// How far `product` is on `id`, once it has told its tools.
    pub fn at(&self, id: u64, product: Product) -> Option<At> {
        let machine = self.machines.iter().find(|machine| machine.id == id)?;
        (!machine.tools.is_empty()).then(|| machine.at(product))
    }

    fn machine(&mut self, id: u64) -> Option<&mut Machine> {
        self.machines.iter_mut().find(|machine| machine.id == id)
    }

    /// Whether `id` has told its tools on this connection.
    pub fn is_told(&self, id: u64) -> bool {
        self.machines.iter().any(|machine| machine.id == id && machine.told)
    }

    /// A tool of a machine, as its gasho-daemon told it.
    pub fn tool(&self, id: u64, product: Product) -> Option<&SetupTool> {
        self.machines.iter().find(|machine| machine.id == id)?.tool(product)
    }

    /// The machines, with what each is called and how far `product` is on it.
    pub fn on(&self, product: Product) -> impl Iterator<Item = (u64, &str, At)> {
        (self.machines.iter()).map(move |machine| (machine.id, machine.name.as_str(), machine.at(product)))
    }

    fn those(&self, product: Product, is: impl Fn(&At) -> bool) -> Vec<u64> {
        (self.on(product).filter(|(_, _, at)| is(at)))
            .map(|(id, ..)| id)
            .collect()
    }

    /// The machines without `product`, and with none coming.
    pub fn lacks(&self, product: Product) -> Vec<u64> {
        self.those(product, |at| *at == At::Missing)
    }

    /// The machines whose `product` is to be logged in to.
    pub fn owes(&self, product: Product) -> Vec<u64> {
        self.those(product, |at| *at == At::Login)
    }

    /// Whether the login of `product` on `machine` can be made from here: Qwen Code's cannot.
    pub fn can_login(&self, machine: u64, product: Product) -> bool {
        let machine = self.machines.iter().find(|on| on.id == machine);
        product == Product::Git || (machine.and_then(|on| on.tool(product))).is_some_and(|tool| tool.can_login)
    }

    pub fn card(&self, product: Product) -> Card {
        let all: Vec<At> = self.on(product).map(|(_, _, at)| at).collect();
        let any = |is: fn(&At) -> bool| all.iter().any(is);
        let (running, waiting) = (any(|at| *at == At::Running), any(|at| *at == At::Waiting));
        if any(|at| matches!(at, At::Failed(_) | At::Manual(_))) && !running && !waiting {
            Card::Failed
        } else if any(|at| *at == At::Login) {
            Card::Login
        } else if any(|at| *at == At::Missing) {
            Card::Missing
        } else if running {
            Card::Running
        } else if waiting {
            Card::Waiting
        } else {
            Card::Done
        }
    }

    /// Whether an agent is on one of the machines.
    pub fn has_agent(&self) -> bool {
        let there = |product| self.on(product).any(|(_, _, at)| matches!(at, At::Login | At::Done));
        Product::ALL.into_iter().filter(|product| product.is_agent()).any(there)
    }

    /// What the person is to agree to for `product` to go on `only`, or on every machine without it.
    pub fn terms(&self, product: Product, only: Option<u64>) -> Option<Terms> {
        let mut machines = self.lacks(product);
        machines.retain(|id| only.is_none_or(|only| only == *id));
        (!machines.is_empty()).then_some(Terms { product, machines })
    }

    /// Asks for what the person agreed to.
    pub fn install(&mut self, agreed: Agreed) {
        for id in agreed.machines {
            if let Some(machine) = self.machine(id) {
                machine.refused.retain(|(product, _)| *product != agreed.product);
                machine.wanted.insert(agreed.product);
            }
        }
    }

    /// Asks again for what failed: its terms were agreed to before. A machine where the person was to run a command is
    /// looked at again rather ([`Self::manual`]).
    pub fn again(&mut self, product: Product) {
        self.again_on(product, None);
    }

    /// [`Self::again`] on the machine `only` alone, where there is one.
    pub fn again_on(&mut self, product: Product, only: Option<u64>) {
        for machine in &mut self.machines {
            if only.is_none_or(|only| only == machine.id) && matches!(machine.at(product), At::Failed(_)) {
                machine.refused.retain(|(refused, _)| *refused != product);
                machine.wanted.insert(product);
            }
        }
    }

    /// The machines where the person is to run a command for `product`.
    pub fn manual(&self, product: Product) -> Vec<u64> {
        self.those(product, |at| matches!(at, At::Manual(_)))
    }

    /// Takes all the tools of a machine, as `setup.get` is answered.
    pub fn told(&mut self, id: u64, tools: Vec<SetupTool>) {
        if let Some(machine) = self.machine(id) {
            machine.tools = tools;
            machine.told = true;
        }
    }

    /// Takes a tool of a machine, as it is now.
    pub fn told_one(&mut self, id: u64, tool: SetupTool) {
        let Some(Machine { tools, .. }) = self.machine(id) else {
            return;
        };
        match tools.iter_mut().find(|known| known.id == tool.id) {
            Some(known) => *known = tool,
            None => tools.push(tool),
        }
    }

    /// What is to be asked of the gasho-daemon of `id` now, and is with this: nothing before it has told its tools, and
    /// not what it turned out to have.
    pub fn take_wanted(&mut self, id: u64) -> Vec<Product> {
        let Some(machine) = self.machine(id).filter(|machine| machine.told) else {
            return Vec::new();
        };
        let mut wanted = std::mem::take(&mut machine.wanted);
        wanted.retain(|product| !machine.tool(*product).is_some_and(|tool| tool.installed));
        machine.asked.extend(&wanted);
        Product::ALL
            .into_iter()
            .filter(|product| wanted.contains(product))
            .collect()
    }

    /// Takes the answer to what was asked: why not, where it was refused.
    pub fn answered(&mut self, id: u64, product: Product, refused: Option<String>) {
        if let Some(machine) = self.machine(id) {
            machine.asked.remove(&product);
            if let Some(why) = refused {
                machine.refused.push((product, why));
            }
        }
    }

    /// The connection was lost before the answers came: they are asked for again with the tools.
    pub fn connection_lost(&mut self) {
        for machine in &mut self.machines {
            machine.wanted.extend(machine.asked.drain());
            machine.told = false;
        }
    }
}
