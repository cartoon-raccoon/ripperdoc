# Development Notes

## Terminology

There are some concepts referred to by Nexus that `ripperdoc` refers to by another name. These are listed below, and will be referred to as such throughout this file.

- **Component** - what Nexus calls a file (main or optional). This is to distinguish them from individual mod files (e.g. .archive, .reds), which `ripperdoc` also needs to individually understand.
- **Package** - the archive file (.zip, .7z, .rar) downloaded as a mod file (as referred to by Nexus). This is to distinguish them from *game* archive files, ones that have a `.archive` file extension.

## Intended Usage

This tool is not intended to be a one-stop shop for Cyberpunk mod management. Mod management with `ripperdoc` is still largely manual; users have to download the packages themselves, add compatibility information themselves, test their mods themselves. `ripperdoc` aims to automate the tedious and fragile parts of mod management that are easy to get wrong, so users can focus on actually modding.

`ripperdoc` is intended for use primarily in an interactive shell session. Installing a mod usually requires more information than is usually provided at first invocation, so that information has to be supplied by prompting the user for it; thus, an interactive shell session is necessary. An interactive shell session also allows the tool to give feedback directly to the user (e.g. informing of automatic slug updates).

Nevertheless, it is still possible to use `ripperdoc` in a scripting context, and the command-line arguments needed to supply all required information at invocation do exist. However, `ripperdoc` will not be as flexible in that context, and a lot of conveniences will be lost.

### Modes of Operation

`ripperdoc` can operate in two modes:

- Interactive mode. This is the interactive shell session, where the tool can ask the user questions and get an immediate answer. Ripperdoc is hyper-optimized for this mode, as it gives as much helpful feedback and pointers as it can in this mode.
- Scripting mode. This is used when `ripperdoc` detects that stdin is not a TTY. In this mode, if required information is missing, the tool will fail at the step in encounters the missing information, with a "missing information" error.

### Example Session: Installation

This is an example session of installing the main file of a mod. Note that this is not the finalized interface, it is just an illustrative example.

The user invokes Ripperdoc (command name is `ripper`):

```bash
$ ripper install "some-mod-file (for 2.5)-2.3.14-10492.zip"
# output is in text blocks below
```

This begins an interactive session with `ripperdoc`. It starts by identifying the exact file and mod, first through its MD5 hash, then by parsing the filename, before falling back to manual entry. Nexus formats filenames with version and mod ID, so those pieces of information can easily be retrieved from the filename using a well-crafted regex.

`ripperdoc` then takes the file and calculates its MD5 hash, then uses the hash to retrieve the file information from the Nexus API. It displays:

```text
Welcome to Ripperdoc, initializing...
[*] Detected base game version 2.5 installed
[*] Detected Phantom Liberty installed

Installing "some-mod-file (for 2.5)-2.3.14-10492.zip"...

Calculated MD5, retrieving file information...

Identified `some-mod-file (for 2.5)-2.3.14-10492.zip` as main file `2.5 Version` from the mod "Some Mod (now for 2.5)", Nexus ID 10492. Is this correct? [y/n]
```

If Ripperdoc cannot identify the source mod through its MD5 hash, it then attempts to parse the filename:

```text
Unable to identify `some-mod-file (for 2.5)-2.3.14-10492.zip` through its MD5 hash. Parsing filename...
Extracted tentative Nexus Mod ID 10492 from the filename. Press ENTER to accept, or if this is incorrect, type in the correct ID:
```

If that too fails, it then falls back to user entry:

```text

Unable to retrieve information for file `some-mod-file (for 2.5)-2.3.14-10492.zip` from Nexus. Beginning manual entry...
Please select the source platform - [N]exus or [G]itHub: N
Please enter the Nexus ID: 10492
Retrieving information for mod with ID 10492...
Found mod "Some Mod (now for 2.5)". Please indicate which file corresponds to "some-mod-file (for 2.5)-2.3.14-10492.zip":

-- Main Files: --
[1] 2.5 Version
[2] 2.31 Version

-- Optional Files: --
[3] Some optional file

Enter a number from 1-3: 1
Installing "some-mod-file (for 2.5)-2.3.14-10492.zip" as main file "2.5 Version" of mod "Some Mod (now for 2.5)".
```

If looking up the file by MD5 failed, then it is likely the file does not exist on Nexus; parsing and manual ID entry is the fallback. If both lookups failed, selecting Nexus at manual entry will cause Ripperdoc to display the following and then exit with an error:

```text
Please select the source platform - [N]exus or [G]itHub: N
Unfortunately both MD5 hash and Nexus ID lookup failed. It is likely that this mod does not exist on Nexus.
If this mod also exists on GitHub, please try again with `ripper install --source=github`.

NexusMods and GitHub are the only supported sources. If this mod comes from another source, this tool is unable to manage it. Sorry! :(
```

Note that if the **parsing** failed, not the post-parse lookup, Ripperdoc will jump straight to manual user entry. If the user-provided Nexus ID also fails, only then the above message is shown.

Choosing GitHub as a source will result in the user having to enter far more information down the line, so we won't cover that here.

Once information has been pulled from Nexus, Ripperdoc has everything it needs, including upload dates and history. It can therefore check various things, such as upload date against game version:

```text
[*] This file was uploaded to Nexus on 21 Oct 2026 at 16:42, on or before the release date of your detected game version 2.5.
Would you like to [c]ontinue normally, continue but [m]ark this mod as version-incompatible, or [q]uit?
```

Or for outdatedness:

```text
[*] This file is outdated. It was uploaded on 21 Oct 2026 at 16:42; the latest version of this file was uploaded on 10 Nov 2026 at 12:37.
Would you like to [c]ontinue, [u]pdate (opens the mod page), or [q]uit?
```

If the user chooses to update, it opens the mod for them and exits.

In order to reduce the number of prompts, Ripperdoc can be configured to skip these two checks.

Using the mod's name (in this case "Some Mod (now for 2.5)"), it creates the slug:

```text
Generated slug `some-mod` for the mod "Some Mod (now for 2.5)".
Press ENTER to accept, or type in a custom slug:

Generated slug `2-5-version` for the main file "2.5 Version".
Press ENTER to accept, or type in a custom slug:

This file can be addressed in the future using the identifier `some-mod=2-5-version`.
```

The slug can be automatically generated through a text-processing pipeline, such as by stripping out anything after colons, or between parentheses, etc.

Ripperdoc then moves on to registering dependencies. It first checks DLC dependencies: Suppose `some-mod` requires Phantom Liberty, and the user doesn't have it:

```text
[*] The Phantom Liberty DLC is listed as a requirement, but is not installed. This mod cannot be enabled without it.
```

For recognized core mods, it can skip asking the user, or infer dependencies from file paths, and only ask the user if it is genuinely unsure:

```text
Registering dependencies...

[*] Registered `cet` (core) as a requirement.
[*] Registered `red4ext` (core) as a requirement.
[*] Registered `native-interactions-framework` (core) as a requirement.
[*] TweakXL is not listed as a requirement, but the mod's files contain the path `r6/tweaks`, and YAML files exist along that path. Infer `tweakxl` as a requirement? [y/n]
[!] "Some Mandatory Dependency" is listed as a dependency, but is not installed. This mod cannot be enabled without it.
```

In Ripperdoc, mods can be user-marked as "core", which has affects how they act during bisection, among other things. When a core mod is being processed, a `(core)` annotation is printed to indicate that.

In the first three "Registered..." lines of the above output, Ripperdoc is relying on the information retrieved from Nexus earlier. If a mod (core or not) is listed as a requirement *and* is installed, Ripperdoc automatically registers it as a dependency without having to ask the user. (This is why I truly hope the Nexus API supplies optionality information, because it would eliminate the vast majority of prompts.) Also notice for automatically registered mods, their slug is used. This is because they are already installed.

If the Nexus API indicates whether requirements are optional or not, Ripperdoc can then also automatically infer optionality on dependencies. If not, a workaround can be something like searching for "optional" in the requirement description field, since mod authors often write a note to indicate optionality. This assumption can be toggled on or off via a config key, depending on the user's risk appetite.

If Ripperdoc genuinely needs to ask:

```text
[!] "Some Other Mod" (ID 2918) is listed as a requirement, but is not installed. Is this an optional requirement? [y/n] n
"Some Other Mod" was marked as a mandatory requirement, but is not installed. This mod cannot be enabled until it is.
```

In the case where mod authors list an optional requirement to advertise (e.g. Atelier Mods), it treats them as optional. `disable` only recurses to mandatory dependencies; add `--optional` to also recurse to optional dependencies.

If the mod was marked as version-incompatible earlier on, this will also be shown:

```text
[!] This file was marked version-incompatible with the currently installed game version 2.5. It cannot be enabled.
This can be changed with `ripper mod edit`.
```

Ripperdoc then asks the user if they would like to declare any incompatibilities:

```text
If you know of any incompatibilities this mod or file might have, would you like to enter them now? [y/n] y

- Is this a [m]od-level or [f]ile-level incompatibility? m
- Please enter the identifier for the incompatibility: some-other-mod
Would you like to [e]nter another incompatibility or [c]ontinue with installation? c
```

This might be streamlined by using special formatting instead of asking for each piece of information one at a time. For example, the user might indicate a mod level incompatibility by prefixing `mod:` to the identifier, but that's defining syntax that users will have to read the docs for. Prompting the user for each piece of information is more intuitive. For flexibility, the desired approach can be set in the config file.

Ripperdoc then installs the file and validates state:

```text
`some-mod-file (for 2.5)-2.3.14-10492.zip` is ready to be installed. Proceed? [y/n] y

Installing `some-mod-file (for 2.5)-2.3.14-10492.zip` as main file `2.5 Version` of mod `Some Mod (now for 2.5)`...

Main file "2.5 Version" from mod "Some Mod (now for 2.5)" has been successfully installed, and is currently disabled. You can enable it with:
`ripper enable some-mod=2-5-version`

You can also use `ripper mod edit some-mod=2-5-version` to edit its metadata.

Aggregate state consistency validated, no errors to report.
```

### Example Session: Update

Updating a component also goes through the `install` subcommand, since Ripperdoc can detect the file and check if it is already installed. If so, Ripperdoc instead updates the file.

We'll use the same example file as above, but assume a previous version was already installed.

```bash
$ ripper install "some-mod-file (for 2.5)-2.3.14-10492.zip"
# output is in text blocks below
```

This starts the tool:

```text
Welcome to Ripperdoc, initializing...
[*] Detected base game version 2.5 installed
[*] Detected Phantom Liberty installed

Installing "some-mod-file (for 2.5)-2.3.14-10492.zip"...

Calculated MD5, retrieving file information...

Identified `some-mod-file (for 2.5)-2.3.14-10492.zip` as main file `2.5 Version` from the mod "Some Mod (now for 2.5)", Nexus ID 10492. Is this correct? [y/n]
```

If this fails, Ripperdoc will go through the same fallback sequence as outlined above.

However, now Ripperdoc detects that this file is already installed, in which case it performs an update instead of an install. It will check the contents of the two versions of the files using a SHA256 hash. If the files are identical, it will warn the user:

```text
`2.5 Version` from mod "Some Mod (now for 2.5)" is already installed, performing update.

[*] The installed version of this file and the updated version of this file appear to be identical. An update might not be needed.
Update anyway? [y/n]
```

There are also other ways of checking if the file being updated is the same as the one already on disk, e.g. Nexus file ID, upload date, etc.

TODO

### Example Session: Enable

#### Example 1: Successful Enable

We use the mod from the previous example session, and assume all mandatory requirements have been installed.

The user invokes Ripperdoc, addressing at the mod level:

```bash
$ ripper enable some-mod
# output is in text blocks below
```

Ripperdoc then performs dependency and incompatibility resolution, enables mandatory dependencies, and then enables the mod itself:

```text
Welcome to Ripperdoc, initializing...
[*] Detected base game version 2.5 installed
[*] Detected Phantom Liberty installed

Enabling mod "Some Mod (now for 2.5)" (Nexus ID 10492)...

Resolving dependencies and incompatibilities...

[*] Phantom Liberty is installed.
[*] `cet` is installed and enabled.
[*] `red4ext` is installed and enabled.
[*] `native-interactions-framework` is installed and enabled.
[*] `tweakxl` is installed and enabled.
[*] `some-mandatory-dep` is installed, and will be enabled.
[*] `some-optional-dep` is installed as an optional requirement. Enable it? [y/n] y

Please select which main file to enable:

[1] 2.5 Version
[2] 2.31 Version

Enter a number from 1-2: 1

There is one optional file:

- Some optional file (some-mod@some-optional-file)

Enable it as well? [y/n] y

All dependencies have been resolved successfully, and `some-mod` can be enabled. Proceed? [y/n] y

Enabling `some-mod` and its components...

"Some Mod (now for 2.5)" has been enabled successfully. The following components have been enabled:
- Main File "2.5 Version" (some-mod=2-5-version)
- Optional File "Some optional file" (some-mod@some-optional-file)

The following component is disabled:
- Main File "2.31 Version" (some-mod=2-31-version)

Aggregate state consistency validated, no errors to report.
```

If main files are not exclusive, more than one main file can be selected to be enabled at the "select which main file" step.

#### Example 2: Failed Enable - Incompatibility

We use the mod from the previous example session again.

For this example, consider that there is another mod "Some Other Mod" (slug `some-other-mod`) that is incompatible with `some-mod`, and currently active.

The user invokes Ripperdoc with the same command as before:

```bash
$ ripper enable some-mod
# output is in text blocks below
```

Ripperdoc then performs dependency and incompatibility resolution, identifies "Some Other Mod" as being enabled and incompatible, collects all problems, and then exits with an error.

```text
Welcome to Ripperdoc, initializing...
[*] Detected base game version 2.5 installed
[*] Detected Phantom Liberty installed

Enabling mod "Some Mod (now for 2.5)" (Nexus ID 10492)...

Resolving dependencies and incompatibilities...

[!] Incompatibility detected: in conflict with "Some Other Mod" (some-other-mod), which is currently enabled.

Unable to enable "Some Mod (now for 2.5)" for the following reasons:

It would conflict with the following:
- Mod "Some Other Mod" (some-other-mod).

To enable this mod, first disable any conflicts with `ripper disable`.

Aggregate state consistency validated, no errors to report.
```

However, if a compatibility patch exists, Ripperdoc can detect it and prompt the user. Suppose "Some Other Mod" has a compatibility patch as an optional file "Some mod compat" (slug `some-other-mod@some-mod-compat`). Ripperdoc would pick up on it and ask the user if they would like to enable it:

```text
Resolving dependencies and incompatibilities...

[!] Incompatibility detected: in conflict with "Some Other Mod" (some-other-mod), which is currently enabled.

A compatibility patch is available as an optional file on "Some Other Mod", "Some mod compat" (`some-other-mod@some-mod-compat`). Enable it? [y/n]
```

Of course, if that patch is again incompatible with, say, "Yet Another Mod" (`yet-another-mod`), which is also enabled, Ripperdoc can detect that before ever prompting the user:

```text
Resolving dependencies and incompatibilities...

[!] Incompatibility detected: in conflict with "Some Other Mod" (some-other-mod), which is currently enabled.

A compatibility patch is available as an optional file on "Some Other Mod", "Some mod compat" (`some-other-mod@some-mod-compat`), but it is incompatible with "Yet Another Mod" (yet-another-mod), which is currently enabled.
```

As can be seen by the formatting, Ripperdoc can report multiple incompatibilities at once, to save the user time and give all necessary information at once.

#### Example 3: Failed Enable - Missing Dependency

We use the mod from the previous example session again.

For this example, consider that the mod has the mod "Some Mandatory Dep" as a (mandatory) dependency, but it is not installed. Note that non-installed entities do not have a slug, as slugs are assigned at install time.

The user invokes Ripperdoc with the same command as before:

```bash
$ ripper enable some-mod
# output is in text blocks below
```

Ripperdoc then performs dependency and incompatibility resolution, identifies "Some Mandatory Dep" as a missing dependency, collects all problems, and then exits with an error.

```text
Welcome to Ripperdoc, initializing...
[*] Detected base game version 2.5 installed
[*] Detected Phantom Liberty installed

Enabling mod "Some Mod (now for 2.5)" (Nexus ID 10492)...

Resolving dependencies and incompatibilities...

[*] Phantom Liberty is installed.
[*] `cet` is installed and enabled.
[*] `red4ext` is installed and enabled.
[*] `native-interactions-framework` is installed and enabled.
[*] `tweakxl` is installed and enabled.
[!] Missing dependency detected: mod "Some Mandatory Dep" (Nexus ID 5728) is a mandatory requirement, but is not installed.

Unable to enable "Some Mod (now for 2.5)" for the following reasons:

The following dependencies are not installed:
- Mod "Some Mandatory Dep" (Nexus ID 5728)

To enable this mod, first install any missing dependencies with `ripper install`.

Open the Nexus pages of the missing dependencies? [y/n] y

Opening the Nexus mod page for "Some Mandatory Dep"...

Aggregate state consistency validated, no errors to report.
```

## Core Concepts

### Management

To install or uninstall a mod does not mean that the mod is installed to the game directory. In this case, installation means that a mod has been placed under the management of this tool. It is similar in concept to something like `chezmoi manage`.

Similarly, to uninstall a mod means that the mod has been removed from the management of this tool, similar to something like `chezmoi forget`.

The operations that actually make a mod active or inactive within the game files are the enable and disable operations. These are what copy the mod files to the game install directory. Unlike general-purpose mod managers, enabling and disabling a mod in `ripperdoc` is dependency and compatibility aware, and can fail if, for example, other mods depend on a mod to be disabled, or if a mod to be enabled is incompatible with a currently-enabled mod.

### Entities

Entities are the core abstraction that `ripperdoc` is built around. They are the fundamental objects that this tool manipulates.

Mods are not the only things that can be enabled and disabled. Individual components (main and optional components) can be too. An entity is the generic representation of anything that can be enabled or disabled. An entity is either a mod or a component. Components are further split into main and optional components.

**Additional terminology:** Entities that own other entities (i.e. mods - they are the only example of this) are called *composite* entities. Otherwise, they are called *simple* entities. A component and a simple entity are exactly equivalent.

Every entity has four attributes:

- A UUID - the internal, permanent identifier. It never changes, even if the slug does.
- A slug - the user-facing identifier (see "Identifying a Mod").
- A DirTree - the files contained within that entity (see "Architecture").
- A State - the current status of the entity (see Entity Operations and State below).

Every entity supports two core operations: enable and disable. What these do depends on the kind of entity. For example, the effect of `enable` on a composite Entity like a mod is different from its effect on a simple entity like a component.

Ownership (at the entity level) is only one level deep: mods own components, and components never own other components (but do own files - see below). No new kinds of entity are expected beyond mods, main components, and optional components.

#### Operations and State

So, what exactly does `enable` or `disable` do to an entity? Fundamentally, they change its *state*. There are two main states that all entities can have (enabled and disabled), and a secret third state: dependable, which is only used for dependency resolution.

For simple entities, being enabled has a simple definition: Their owned files are in the game directory. Being disabled is the opposite: their owned files are *not* in the game directory. For composite entities, whether they are enabled or disabled is defined by the state of their constituent components. As such, a composite entity being enabled is defined as either having at least one active main component, or having at least one active freestanding optional component.

TODO (formalize states and operations: suppressed/unsuppressed, enabled/partial/disabled, dependable/non-dependable)

#### Exclusive Main

A mod can be marked as exclusive main. Only one main component of an exclusive-main mod can be enabled at once. Enabling a second main component either disables the currently enabled main component if `--swap-main` is provided, or fails.

Since the majority of mods only support one enabled main component at a time (which is exactly what exclusive main is), this flag is enabled by default. The few exceptions are e.g. weapon mods that add one weapon per main component, or hairstyle mods that do the same thing (one hairstyle per main component).

When an exclusive-main mod with multiple main components is enabled, it has to decide which main component to enable. Since mods have to be installed one component at a time, selecting a default main component is easy: The first main component to be installed is the default. The default main can be changed using `mod edit --default-main`.

#### Freestanding

An optional component can be marked as freestanding. A freestanding optional component can be enabled without any main component. Enabling a non-freestanding optional component fails if its main component is not enabled. The flag can be toggled with `mod edit --freestanding`.

#### Configuration File

A file owned by a mod can be marked as a configuration file. This file contains the configuration of the mod, and `ripperdoc` will ignore the file when updating the owning mod. If the file does not exist in the mod's DirTree, it will be added and accounted for during updates.

Note: while files are owned by components, configuration applies at a mod level. The exact semantics will be deferred to implementation time.

### Dependencies and Dependability

Some mods might require the functionality of another mod or one of its files to work correctly. This is called a dependency. Entities can declare a dependency relation on another entity, where the first entity (referred to as the *dependent*) is said to depend on (or to require) the second (the *dependency*). For a dependent to be validly enabled, all of its dependencies must be able to be validly enabled. The set of dependency relations is called a dependency graph, and is used by `ripperdoc` to ensure that the install state is consistent and correct, by also enabling dependencies of the target of an enable operation, or refusing to disable a dependency of another enabled entity, among other things.

Dependability is distinct from an entity's active state. It describes whether an entity counts as enabled for the purposes of dependency resolution. An entity being disabled necessarily makes it non-dependable, but being enabled does not necessarily make it dependable.

For simple entities, dependability is equivalent to being enabled: an enabled simple entity is dependable, and a disabled simple entity is non-dependable. For composite entities, dependability is derived from the active states of their constituent components. It is not stored as an independent state or flag. The exact rules for determining the dependability of a partially enabled composite entity are still TBD.

Dependability is intrinsic to the entity being checked; it does not depend on which entity declares the dependency. Dependencies target entities directly, rather than abstract capabilities or functionality provided by those entities. If a mod requires an entire mod, its dependency targets the composite entity. If it only requires a particular component, its dependency targets that component. The functionality or resources provided by an entity may explain why another entity depends on it, but do not themselves constitute the dependency target.

This reflects the conventions of Cyberpunk modding. NexusMods allows mod authors to declare requirements on other mods, but does not provide a mechanism for declaring requirements on specific functionality. More granular requirements are therefore communicated through mod descriptions and instructions concerning individual files (components). `ripperdoc` can represent these relationships more precisely by allowing dependencies to target individual components.

Dependability is only concerned with satisfying dependencies. It does not account for incompatibilities or other conflicts that may arise when enabling an entity. These are separate constraints and must be checked independently.

#### Alternative Dependency Targets

In some cases, a requirement can be satisfied by more than one entity. For example, a mod may require either another mod in its entirety or a particular optional component of that mod, where the optional component provides only the resources needed by the dependent mod and may be (as seen in one particular case) incompatible with the full mod. This is different from an optional dependency: the requirement must still be satisfied, but there are multiple acceptable targets.

Such relationships could be represented as a requirement with multiple alternative entity targets. At least one target must be dependable for the requirement to be satisfied. The targets remain ordinary entities; this does not introduce a separate capability or provider abstraction. In particular, `ripperdoc` does not need a general-purpose `provides` system like those used by package managers such as `pacman`. Alternative providers and interchangeable implementations are sufficiently uncommon in Cyberpunk modding that a more elaborate abstraction is not presently justified.

Alternative targets introduce a complication: dependency targets are ordinarily references to entities already present in `ripperdoc`'s managed state. An uninstalled entity has no internal UUID or slug and cannot yet be represented as a normal entity. Requiring every alternative to be installed before declaring the dependency would be undesirable, since the user may only intend to use one of them.

A possible solution is to allow Nexus identifiers to be used as external references to uninstalled alternative targets. Nexus assigns numerical IDs to mods, and appears to assign IDs to individual files (components) as well. A mod can therefore be referenced by its Nexus mod ID, and a component by its Nexus file ID, potentially alongside the parent mod ID. ripperdoc can use its existing Nexus API integration to look up the referenced object and retrieve its metadata. Once the object is installed and incorporated into managed state, the dependency can refer to its ordinary internal entity identity. The external Nexus identifier is thus a means of resolving an entity, not a replacement for its UUID.

This approach is Nexus-specific, but that is acceptable given that these alternative dependency relationships arise from Nexus's conventions. It also avoids requiring an authoritative catalogue of every available mod: ripperdoc only needs to resolve the particular external references supplied by the user. The exact API fields and identifiers used for individual components need to be verified.

Alternative dependency targets are an exceptional case, and support for them should remain proportionate to their expected frequency. The ordinary dependency model remains a direct relationship between concrete entities. The exact representation and CLI syntax for grouped alternative targets are TBD.

### Files

A file is an individual file with an extension (e.g. .archive, .reds, .lua). Files are owned by components, and form permanent leaf nodes in a DirTree. Important to note is that files are **not** entities; they cannot be individually enabled or disabled; they do not have a UUID, or a slug, or a DirTree. The only attribute that files share with entities is load order, and even then that is only defined for archive files.

Since load order can be specified at the archive file level, `ripperdoc` can track load order at the file level. Load order is the only attribute that exists on both entities and files. A load order attribute on a mod applies to all its components as a whole; a load order attribute on a component applies to all its archive files as a whole; a load order attribute on an archive file applies to it only. (TBD: load order conflicts between levels)

`ripperdoc` can recognize a file type (e.g. Archive file, Redscript code, CET Lua code) by its extension and path. For example YAML files in `r6/tweaks` are recognized as Tweak files that require TweakXL. This file recognition is used to infer core dependencies (e.g. a mod containing Tweak files requires TweakXL; a mod containing Lua files in `bin/x64/plugins/cyber_engine_tweaks/mods` requires CET), among other things (exactly what is still TBD).

#### Ownership and Overwrites

Different components must never write to the same file. In practice, this does not happen between well-formed mods. If it does, something has gone very wrong. If a mod would overwrite another mod's file, the two mods are immediately marked as incompatible, and the enable fails.

Overwrites should also never happen during an update. An update always disables the mod being updated first, so its files are no longer in the game directory. This also ensures that there are no artifacts left behind after an update: some updates actually remove files, so simply overwriting the old version's files might leave residual files from the old version.

Shared directories are normal. Many mods write into the same directories (e.g. `archive/pc/mod`). Only file collisions are a problem.

There are two exceptions:

- Optional components - an optional component can replace a file from its own mod's main component. This is the only legitimate overwrite, and it is rare.
- Bundled dependencies - a mod package might include a copy of one of its dependencies. If an overwrite would hit a file owned by one of the mod's dependencies, the file is skipped silently. Otherwise, the operation bails.

### Stage and Deploy

While enable and disable (generally) operate on individual entities, there is also the option for a batch-based workflow - stage and deploy. These are operations that build on the core enable and disable operations, and come in handy when testing mod compatibility. Staging works similarly to `git` operations, like `git add` and `git commit`.

The stage and deploy operations revolve around a staging pool. This is a pool of entities that is maintained between invocations, and (as the name suggests) is a staging area, similar to staged files in Git. There is only one staging pool at any given time.

Stage and unstage are individual entity operations. Staging an entity enables it (by default, can be left disabled with `--no-enable`), and adds it to the staging pool. This state persists between invocations, similar to `git` staging. Similarly, unstaging an entity disables it and removes it from the staging pool. `unstage --all` unstages all currently staged entities and clears the staging pool. `enable` and `disable` operate on the staging pool when supplied with the `--staging-pool` argument, enabling or disabling all the entities in the pool in one operation. Note that enabled and disabled state is still an entity-specific state, and does not apply to the staging pool as a whole. It is possible for some entities within a staging pool to be disabled, and others to be enabled.

Deploy is a staging pool operation. Conceptually, it merges all staged entities into the main enabled pool. Basically, it clears the staging pool without disabling the staged entities. Deploying by default requires all entities in the staging pool to be enabled, but this can be sidestepped by supplying the `--unstage-disabled` flag, which unstages all disabled entities in the pool before deploying.

### Caveats

While dependencies are pulled automatically from the Nexus API, the requirements section of a modpage is often abused by mod authors to advertise their other mods. This is often seen in Virtual Atelier modpages, where mod authors list their clothing mods whose items are sold by this atelier. Additionally, other dependencies are often optional. As such, when installing a mod, `ripperdoc` will have to ask the user for additional information on dependency optional-ness. To cut down on the number of questions, if a requirement is already installed and enabled, or is a known core mod, it is skipped and automatically marked as a dependency.

Compatibility information is listed on the modpage, and is often human-readable and cannot be parsed by a program. As such, all compatibility information will have to be entered manually by the user using the `mod` subcommand. Support for automatically parsing and populating compatibility information will *not* be added. This tool cannot and will not serve as a substitute for due diligence in reading the mod page and bug reports, and ingame testing.

## Identifying a Mod

A mod can be identified by a slug (i.e. a short generated name), its NexusMods ID, or a GitHub repository (`user/repo`).

### Slugs

A slug is a short, unique, memorable name that is generated from the name of the mod (e.g. `enhanced-cyberware`). If the mod comes from Nexus, the name provided by the Nexus API is used. If the mod comes from GitHub, the repository name is used.

Slugs can only contain dashes and lowercase alphanumeric characters. At least one alphabetical character must be present, and the slug cannot have a leading or trailing dash. This is to distinguish them from NexusMods IDs, which are fully numerical, and GitHub repository identifiers, which contain slashes.

Slugs can change over the lifetime of a mod. This can be user-initiated, or automatically (usually from an update). If a slug is automatically changed (e.g. mod version update or rename), `ripperdoc` will print a message reading something like "The slug for this mod has been automatically updated to \<slug\>. You can change this using `mod edit <slug> --slug`.", or ask during the update (Policy TBD).

Slugs are the primary user-facing key for identifying a given mod. As such, several slugs and associated aliases are hardcoded into `ripperdoc`, which will recognize them as core mods. These slugs are:

- `cet`/`cyber-engine-tweaks` - Cyber Engine Tweaks
- `redscript` - RedScript
- `red4ext` - RED4Ext
- `codeware` - Codeware
- `archivexl` - ArchiveXL
- `tweakxl` - TweakXL
- `cybercmd` - cybercmd (used for recognizing when to ignore a dependency)

This hardcoded recognition is generally used when installing mods (to see if the installed mod is one of the above), or for dependency checking. (details TBD) Mods with hardcoded slugs cannot have their slugs changed.

### NexusMods ID

A NexusMods ID is a numerical identifier assigned to a mod when it is uploaded to NexusMods. If a provided identifier is fully numerical, `ripperdoc` will treat it as a NexusMods ID.

### GitHub Repository

Some mod authors make the source code of their mod available on GitHub, and provide it as another avenue from which to download the mod package. If an identifier contains a single slash that is not at the start or end of the string, and otherwise only contains alphanumeric characters, underscores, and dashes, it will be treated as a GitHub repository identifier.

### Internal Identification

Since slugs can change throughout the lifetime of a mod (version changes, mod renames, or user edits), they are not a stable canonical identifier. Internally, `ripperdoc` uses UUIDs as a static, unique, canonical identifier for any given entity (see "Entities" below). Slugs are simply the user-facing identifier.

## Mod Components

What `ripperdoc` calls "components" are what NexusMods calls "files". These are basically the parts that constitute the mod as a whole, and are shipped by Nexus as individual packages. Generally, a component corresponds to a single package. As on Nexus, there are two kinds of components: main components and optional components.

### Main Components

Main components are the primary component of a mod, corresponding to the "Main Files" section, and are usually the only component.

These components will have slugs generated for them from the name provided by Nexus, or from the GitHub repo name (they can also be user-supplied). For mods with multiple main components, if a newly generated slug clashes with an existing slug (because the component names are too similar), the conflict resolution policy will be to append an integer to the slug. For example, say we're installing a secondary main component for a mod with slug `enhanced-cyberware`, that has a main component with slug `main`. If the generated slug for the secondary main component also comes out as `main`, it will be automatically changed to `main-2`. Main component slugs only have to be unique within their mod. For example, two different mods can have a main component with the slug `main`.

A main component can be referenced by appending `=` to the mod slug, and then adding the component slug. Using the example above, the identifier referencing the secondary main component would be `enhanced-cyberware=main-2`.

Rationale: We use `=` because we already use slashes `/` to detect GitHub repo identifiers, and most other non-alphanumeric characters are shell control characters.

TBD: Disambiguate main components using the MD5 hash (available through the v1 API)?

### Optional Components

Optional components correspond to the "Optional Files" section. These are components that are not necessary for the mod to function correctly (hence "optional", duh).

These components will also have slugs generated for them from the name provided by Nexus, or from the GitHub repo name (they can also be user-supplied). An optional component is then referenced by appending `@` to the identifier, and then its slug. For example, to reference the optional component `timers-only` from the mod `live-a-little`, the notation would be `live-a-little@timers-only`. Similar to main components, optional component slugs only have to be unique within their mod.

Since main components generally do not own optional ones (at least I've never seen any), component identifiers cannot be stacked. For example, `live-a-little=game-2-5@timers-only` is not allowed, although this might change if I do find a case of this happening. However, optional components can be incompatible with certain main components (for example, if a mod has one main component for game v2.31 and another for game v2.5, and the optional component only supports game v2.5), so optional components will support incompatibility rules.

### Suppression

Components of a mod can be suppressed. This is basically a mod-level disable, and suppressed components will not be enabled when their parent mod is enabled. As always, when suppressing a component, `ripperdoc` performs dependency resolution, and additionally suppresses any components depending on the component being suppressed. The actual semantics of dependency relations and modelling are yet to be fully formalized, so this is just a handwavy definition for the time being.

Enabled components cannot be suppressed, and `ripperdoc` will fail if suppression of an enabled component is attempted; the component must first be disabled. This ensures that `enable` and `disable` are the final gatekeepers of consistency; suppression just builds on that. This also ensures that dependencies of enabled mods cannot be suppressed at all, since they cannot be disabled individually in the first place.

### Component Handling

NexusMods distinguishes between main files (components), which contain the primary functionality of the mod, and optional files (components), which usually provide add-on functionality. Mod authors can also upload multiple different main components (e.g. to target different game versions), and multiple optional components. Furthermore, optional components can be freestanding (i.e. they can be enabled without enabling any main components). Therefore, `ripperdoc` must account for this. (details TBD)

#### Installing

When installing a component and the mod is already installed, `ripperdoc` will ask the user if the package provided is for an optional component (maybe use edit distance to only ask if package file name similarity is below a certain threshold, detection algorithm TBD), and proceed accordingly (implementation TBD).

## Subcommands

Where `TARG` is used, it means the command can target any entity (see "Entities" below). Where `MOD` is used, mods are the only valid target entity.

### `config`

**Syntax:** `config [OPTIONS]`

Edits `ripperdoc`'s configuration.

**Options and Subcommands:**

TBD

### `install`

**Syntax:** `install [OPTIONS] <PACKAGE>`

Extracts a package, pulls mod and component information from the Nexus API, resolves dependencies, adds the mod files to managed state, optionally enabling it as well. If mod is already installed, performs an update instead (Definition of update TBD).

Automatic unpacking relies on the package's directory structure matching what `ripperdoc` expects (see Features). If `ripperdoc` cannot recognize the directory structure, the user can extract the package manually into a directory with the correct structure, and run `install` pointing at this directory. `ripperdoc` will detect this automatically. Since `ripperdoc` pulls information based on what it can gather from the package filename, installing this way means the user has to provide information that `ripperdoc` can use to pull what it needs. This can be done with the options from `mod edit`, or the `--package` option.

**Options and Subcommands:**

- `--package/-p <PATH>` - if `PACKAGE` is a directory (manual extraction), uses `PATH` as the source package file (todo: elaborate)
- `--enable/-e` - enables the mod after installing, ignored if updating
- `--source/-S` - Select the source platform to use (alternatively, directly enter the ID, since `mod edit` options are supported)
- `--use-nexus-tags/-T` - use the tags specified by Nexus (also a config key `use-nexus-tags`), ignored if updating
- `--use-nexus-category/-C` - use the category specified by Nexus (also a config key `use-nexus-category`), ignored if updating
- all options from `mod edit` can also be used here, and can be used while updating.

### `uninstall`

**Syntax:** `uninstall [OPTIONS] <TARG ...>`

Disables the target(s) if enabled, then deletes from managed state, optionally recursing to its dependencies.

**Options and Subcommands:**

- `--recursive/-r` - also uninstalls the target's dependencies that no other entities depend on
- `--preserve-package/-p [PATH]` - places the package file at `PATH`, current directory if unspecified

### `enable`

**Syntax:** `enable [OPTIONS] [TARG ...]`

Checks for incompatibilities and conflicts, performs dependency resolution, then enables the target and its dependencies (see Core Concepts for definition of "enable").

**Options and Subcommands:**

- `--swap-main/-m` - only has an effect if the target is a main component and the parent mod is flagged as exclusive-main. When supplied, implicitly disables the currently-enabled main before swapping to the target.
- `--staging-pool/-s` - target the staging pool; if provided, then `TARG` must not be present, required otherwise
- `--force/-f` - skip dependency and incompatibility checks

### `disable`

**Syntax:** `disable [OPTIONS] [TARG ...]`

Checks dependencies, then disables the target (see Core Concepts for definition of "disable").

**Options and Subcommands:**

- `--staging-pool/-s` - target the staging pool; if provided, then `TARG` must not be present, required otherwise
- `--recursive/-r` - also disables the target's dependencies that no other mods depend on
- `--force/-f` - skip dependency checks

### `outdated`

**Syntax:** `outdated [OPTIONS]`

Pulls latest mod info from the Nexus API and displays mods that need updating.

**Options and Subcommands:**

- `--since/-d <DATE>` - instead show mods that were updated after the (d)ate `DATE` (date format TBD).

### `stage`

**Syntax:** `stage [OPTIONS] <TARG ...>`

Adds the specified targets and any disabled dependencies to the staging pool, and then enable it (by default).

**Options and Subcommands:**

- `--no-enable/-x` - do not also enable the targets
- `--nonrecursive/-n` - do not stage dependencies; if present, implies `-x`

### `unstage`

**Syntax:** `unstage [OPTIONS] [TARG ...]`

Removes the specified targets and any eligible (definition TBD) dependencies from the staging pool, and then disables them (by default).

**Options and Subcommands:**

- `--no-disable/-x` - do not also disable the targets
- `--all/-a` - unstage all targets and clear the staging pool; if provided, then `TARG` must not be present, required otherwise
- Option to skip dependencies TBD

### `deploy`

**Syntax:** `deploy [OPTIONS]`

Deploy all targets in the staging pool (see Core Concepts for definition of "deploy").

**Options and Subcommands:**

- `--unstage-disabled/-d` - unstages all (d)isabled targets in the staging pool before deploying

### `mod`

**Syntax:** `mod <SUBCOMMAND>`

Performs operations on a target, e.g. updating compatibility info, opening the modpage, etc.

*Implementation Note:* The install state **must** be validated during `mod edit`, before any changes are committed to the state, since it can affect the consistency of the install state (e.g. a disabled mod suddenly becomes a dependency for an enabled mod, two enabled mods suddenly become incompatible). If inconsistencies are found, the `doctor` subroutine must run: identify to the user the discovered inconsistencies and suggest fixes to apply, or discard the edit.

**Options and Subcommands:**

- `info <TARG>` - show target info
- `edit <TARG> <OPTIONS ...>` - edit target info (validity of `TARG` depends on options specified)
  - `--slug/-s <SLUG>` - Set the target's slug identifier
  - `--nexus-id/-N <ID>` - Add a Nexus mod ID (`MOD` only)
  - `--github-id/-G <REPO>` - Add a GitHub repo (`MOD` only)
  - `--author/-a <NAME>` - Set the mod author name. Author name is usually inferred from GitHub repo name, or pulled from the Nexus API.
  - `--category/-c [CATEGORY]` - Set the mod's category, unsets the category if no category is provided (`MOD` only)
  - `--tag/-t <TAG ...>` - Add one or more tags to the mod, tags prefixed with `del:` (e.g. `del:realistic`) will remove them (`MOD` only)
  - `--mark-core/-k` - Mark mod as (k)ore (`MOD` only)
  - `--config-file/-u <FILE>` - Mark a component file as a config file. Prefix `FILE` with `del:` to unmark it.
  - `--default-main/-m <COMPONENT>` - Change the default main component (`MOD` only). Performs dependency resolution to ensure consistency.
  - `--freestanding/-w` - Toggle the freestanding flag. Errors if TARG is not an optional component.
  - `--dependency/-d <TARG ...>` - Add one or more dependencies. Prepend `TARG` with `del:` to remove it as a dependency instead.
  - `--optional/-o <DEP>` - Mark a dependency as optional - warns if specified dependency is a core mod
  - `--incompatible/-x <TARG ...>` - Mark mod as incompatible with one or more mods, prefix `TARG` with `del:` to unmark
  - `--incompatible-game/-g <VER>` - Mark mod as incompatible with a particular game version, prefix `VER` with `del:` to unmark
  - `--load-after/-A <TARG>` - Configure mod to load its archive files after `TARG`
  - `--load-before/-B <TARG>` - Configure mod to load its archive files before `TARG`
  - `--load-first/-F` - Configure mod to load its archive files before any others
  - `--load-last/-L` - Configure mod to load its archive files after all others
  - `--remove-load-rule/-r [TARG]` - Remove the load constraint with `TARG`. If `TARG` is not specified, removes any absolute load rules (e.g. load first, load last).
  - `--force/-f` - Skips validation.
- `suppress <COMPONENT>` - suppresses the specified component.
  - `--disable/-d` - If `COMPONENT` is enabled, disable it before suppressing.
- `unsuppress <COMPONENT>` - unsuppresses the specified component.
- `open <MOD> [OPTIONS]` - Open the mod's Nexus page or GitHub page (prioritizes Nexus, GitHub as fallback)
  - `--github/-g` - Open the mod's GitHub repo page, if any

### `list`

**Syntax:** `list [OPTIONS]`

Lists installed mods.

**Options and Subcommands:**

- `--category/-c <CATEGORY>` - only lists mods of the given category
- `--enabled/-e` - only list enabled mods.
- `--disabled/-d` - only list disabled mods.
- `--tags/-t <TAGS> ...` - only lists mods with the given tags
- `--sort/-s <PRED>` - sort the list order by a given predicate. Prepend `rev:` to the predicate (e.g. `rev:name`) to reverse the order. Valid predicates are:
  - `name` - sort by slugs' alphabetical order.
  - `author` - sort by mod author name in alphabetical order, slug alphabetical order within author clusters.
  - `category` - sort by category alphabetical order, slug alphabetical order within categories, uncategorized mods last.
  - `last-updated` - sort by date of last update.
  - `install-date` - sort by date of install.

### `bisect`

**Syntax:** TBD

Controls the bisection process.

**Options and Subcommands:**

TBD

### `snapshot`

**Syntax:** `snapshot <SUBCOMMANMD>`

Manages snapshots, exact details TBD.

**Options and Subcommands:**

- `take` - Take a snapshot (Full syntax TBD)
- `delete` - Delete a snapshot (Full syntax TBD)
- `apply` - Applies a snapshot (Full syntax TBD)

### `doctor`

**Syntax:** `doctor [OPTIONS]`

Validates the current mod state, prints any inconsistencies and errors found, and suggests fixes. In interactive mode, the user can select which fixes to apply. In scripting mode, it simply prints out the inconsistencies and errors, and exits.

**Options and Subcommands:**

- `--apply-all/-a` - automatically applies all suggested fixes. Useful for scripting mode.
- TBD

### `load-order`

**Syntax:** TBD

Lists or edits the load order of archive files and their corresponding entities.

**Options and Subcommands:**

TBD

### `method-scan`

**Syntax:** `method-scan [OPTIONS]`

Scans redscript and CET files for engine method wrappers and replacers.

**Options and Subcommands:**

- `--operation/-o <OP>` - show only method modifiers corresponding to `OP` (accepted values for `OP` are only `wrap` or `replace`)
- `--class/-c <CLASS>` - show only method modifiers which target `CLASS`
- `--method/-m <METHOD>` - show only method modifiers which target `METHOD`
- `--wraps/-w <ARG>` - Shorthand convenience option (TODO)
- `--replaces/-r <ARG>` - Shorthand convenience option

## Load Order

*Important note about managing load order:* `mod` can only manage load order down to the component level. Managing load order at the file level is done using the `load-order` subcommand.

Load order is controlled by the `--load-*` flags on the `mod` subcommand, which specifies load constraints on entities. This uses `modlist.txt` (check the modding wiki for the correct name) in `archive/pc/mod` to apply the load order. Redscript and CET (afaik) don't provide a method to control their load order, so load order rules only apply to `.archive` files.

There are two kinds of load constraints: relative and absolute. Relative constraints specify an order relative to another target, and are specified using `--load-before` and `--load-after`. Absolute constraints specify an absolute load order (very first or very last), and are specified using `--load-first` and `--load-last`. Constraints can be removed using the `--remove-load-rule` option, which removes any relative load constraints to a specified target, or removes any absolute constraint if no target is specified.

Load order is stored as a list of rules in the mod or component manifest. The final load order is determined using topological sort, and then modlist.txt is written to. Any cycles will cause an error, and the operation will fail. Additionally, any attempt to make a target load after its dependencies should also be rejected (first to load wins conflicts).

One invariant that is naturally enforced by the disallowing of cycles is that only one absolute constraint can exist on a mod at any given time. We do not need to explicitly check for this, as cycle detection will catch it automatically, given the correct encoding. However, we can, as a convenience to the user, catch it in the specific case where the user is adding the opposite absolute constraint on a target that already has one (e.g. `mod edit some-mod --load-last` where `some-mod` already has load first), and offer to automatically delete the existing absolute constraint.

### Mod Splitting

Since modlist.txt handles load order at the individual archive file level, it is possible to split archive files from the same mod across a load order (e.g. load `modA-1.archive`, then `modB.archive`, then `modA-2.archive`). This can be managed with the `load-order` subcommand.

### REDmod

Support for REDmod extends to supporting the `mods` directory, but load order will remain unsupported for now, since very few mods actually use REDmod, and those that do almost always also supply a non-REDmod version. REDmod load order support will *definitely* come at some point (assuming this tool doesn't get abandoned eventually), but the ETA for now is basically indefinite.

## Tags

Mods can have one or more tags, which can be used to filter or group related mods. Only mods can be tagged; components cannot. Tags follow the same naming rules as slugs: Only lowercase alphanumeric characters and dashes, dashes cannot be trailing or leading.

In a command like `mod edit --tag`, prepending `del:` to a tag (e.g. `del:realistic`) will delete the tag from the mod.

## Features

- Non-Nexus support - supports management of mods not installed from Nexus (e.g. RedHotTools)
- Mod install state tracking
  - Tracks enables/disables and deployments, and can roll back to a previous state if needed
  - Can associate install state with a save file, and load the install state associated with that save file
- Core mod awareness
  - Aware of core mods in the ecosystem (e.g. CET, redscript, ArchiveXL, etc.) and accounts for them automatically
  - Mods such as modder's libraries and other modder resources can be marked as core
  - Disregard `cybercmd` requirement - superseded by RED4ext
- Game version awareness
  - Checks if the last update time of a mod was before the release date of the installed game version, and asks for user action
  - When updating a mod, if the last update time is after the release date of the installed game version, auto marks the mod as compatible
  - This is not meant to be an authoritative mark of compatibility, users will still need to test the mod ingame and confirm that it is compatible; this feature is meant to alert users to a *potential* incompatibility, so they can make an informed decision. If a mod does turn out to be incompatible, then `mod edit -g` is right there.
- Root directory awareness
  - Able to recognize if the root directory of a mod package is mergeable with the game install root
  - If not, able to handle some divergent cases
  - Can recognize superfluous files (e.g. item code files, license files) and ignore them automatically
- Dependency resolution - builds a dependency graph, and ensures the state is clean before enabling/disabling a mod
  - Implicit dependency inference - Recognizes file extensions and paths in the mod package that correspond to core mods
  - Bisection - recognizes dependencies during bisect and partitions the mod pool accordingly
- Incompatibility and conflict detection
  - When enabling a mod, detects if it is incompatible with any currently enabled mods
  - Incompatibility information is symmetric (A incompatible with B => B incompatible with A)

## Architecture

This section covers low-level implementation details. The sections above cover the concepts.

### Entity Representation

Entity can be implemented as an enum or a trait. (TBD)

- Trait - each kind of entity gets its own enable and disable implementation, without a `match` expression.
- Enum - the set of entities is closed (mod, main component, optional component), and components never own other components, so an enum fits. Enums also serialize directly with serde, and can be stored without boxing. Separate implementations are still possible: each variant wraps its own struct with its own `impl`, and the enum delegates to it (manually, or with the `enum_dispatch` crate).

#### Entity State

Components are the basic unit of management, and so they are the source of truth for all entity state. Mod state is built up as an aggregate of the state of its components (full semantics TBD, e.g. What does it mean for a mod to be enabled? Partially enabled?).

#### Location of `enable()/disable()`

In order to stay faithful to the abstract entity model, `enable()` and `disable()` will live on the entity object, rather than on the state. The state exposes entities as a borrowed view into the state (`struct EntityMut<'a>`), which exposes the enable and disable operations.

### DirTree

DirTree is a hand-rolled trie-based data structure that represents a directory tree. It transparently handles case normalization, so it can work with case-insensitive filesystems. It must work purely in memory (e.g. merge two DirTrees just to see the result), and it must also drive changes on disk.

The main operation of a DirTree is to merge another DirTree. This is the fundamental operation for applying mod files to the game directory. Directories that exist in both trees are merged normally. Files that exist in both trees are a collision (see "File Ownership and Overwrites").

#### Leaf Nodes

A leaf node is any node that has no children, regardless of its type (file or directory), as such, an empty directory is considered a leaf node.

This means that a node's status as a leaf can change throughout an operation. For example, when a directory is freshly created, it is a leaf node, but as soon as subdirectories or files get added in the same operation, it is no longer a leaf node.

### Applying Changes

All filesystem changes are calculated first, then applied all at once. If any operation fails, the applied changes are rolled back. Changes are never calculated while they are being made.

Applying a change happens in three steps:

1. Merge - merge the DirTrees of all enabled entities into a target tree. This is purely in memory.
2. Diff - compare the target tree with the tree that is currently deployed. The result is a list of FileOps (the plan). This is purely in memory.
3. Apply - perform each FileOp in the plan.

DirTree stays a pure data type. The plan is the only link between DirTrees and the disk.

### FileOp

A FileOp is an enum that represents a single file operation (e.g. `CreateDir`, `Copy`, `Overwrite`).

Invariant: only `FileOp::CreateDir` or `FileOp::RemoveDir` can target a directory (the directory must not yet exist in the former case, and must be empty in the latter). All other operations must target normal files. An operation on a directory would have to be broken down recursively into smaller FileOps anyway, so FileOps only ever target leaf nodes (at the time the op runs) of a DirTree. Additionally, `FileOp::RemoveDir` must only operate on directories owned by `ripperdoc`. Attempting to `RemoveDir` a directory that doesn't appear anywhere in `ripperdoc`'s state should fail.

`FileOp::Overwrite` is rare, because overwrites should only happen for optional components (see "File Ownership and Overwrites"). If the diff produces an `Overwrite` whose target file is owned by a dependency of the mod, the file is skipped. Otherwise, the operation bails.

### Open Questions

These came up in brainstorming, but are not decided yet.

- Freestanding and exclusive main as graph edges - a non-freestanding optional component could be modelled as a dependency on a main component. Exclusive main could be modelled as mutual incompatibility between main components. This would reuse dependency and incompatibility checks, bisect partitioning, and `--force`.
- Bundled dependency check at merge time - the collision is visible during the merge, before the diff. A "dependency always wins" rule at merge time also works no matter which mod was enabled first. Consider only skipping silently when the file hashes match, and warning when they differ.
- Enforcing the FileOp invariant with types - e.g. separate `DirOp` and `FileOp` enums, or separate `FilePath` and `DirPath` newtypes.
- File leaf metadata - each file leaf could store its source path, its owning entity's UUID, and a content hash. The diff could then compare leaves without reading files from disk.
- Crash recovery - in-memory rollback does not run if the process dies mid-apply. A journal written before the apply and removed after it would allow recovery on the next run.
