use crate::spec::{Cc, Env, LinkerFlavor, Lld, TargetOptions, base};

pub(crate) fn opts() -> TargetOptions {
    let mut base = TargetOptions {
        env: Env::Gnu,
        static_position_independent_executables: true,
        ..base::linux::opts()
    };

    // Default to the self-contained `rust-lld` linker on GNU/Linux targets.
    base.linker_flavor = LinkerFlavor::Gnu(Cc::Yes, Lld::Yes);
    base.link_self_contained = crate::spec::LinkSelfContainedDefault::with_linker();

    base
}
