use laravel::db::FromRow;
use serde::Deserialize;
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};

use crate::models::MenuItem;

#[derive(FromRow)]
pub(crate) struct Keyword {
    pub action: String,
    pub phrase: String,
}

#[derive(FromRow)]
pub(crate) struct QuantityTerm {
    pub phrase: String,
    pub quantity: i64,
}

#[derive(FromRow)]
pub(crate) struct Modifier {
    pub name: String,
    pub aliases: Value,
}

#[derive(Deserialize)]
pub(crate) struct CustomizationGroup {
    pub name: String,
    #[serde(default)]
    pub required: bool,
    #[serde(default)]
    pub min_selections: usize,
    pub max_selections: Option<usize>,
    pub options: Vec<CustomizationOption>,
}

#[derive(Deserialize)]
pub(crate) struct CustomizationOption {
    pub name: String,
    #[serde(default)]
    pub aliases: Vec<String>,
    #[serde(default)]
    pub price_delta_cents: i64,
    #[serde(default)]
    pub allow_multiple: bool,
    #[serde(default)]
    pub min_quantity: u32,
    #[serde(default = "default_customization_max_quantity")]
    pub max_quantity: u32,
}

fn default_customization_max_quantity() -> u32 {
    1
}

pub(crate) struct SpeechReplacement {
    pub heard_phrase: String,
    pub replacement_phrase: String,
}

pub(crate) struct SpeechPhraseReplacement {
    pub heard_phrase: String,
    pub replacement_phrase: String,
}

pub(crate) struct OrderVocabulary {
    pub order_keywords: Vec<Keyword>,
    pub quantity_terms: Vec<QuantityTerm>,
    pub size_keywords: Vec<Keyword>,
    pub modifier_keywords: Vec<Keyword>,
    pub shared_modifiers: Vec<Modifier>,
    pub menu_modifiers: Vec<Modifier>,
    pub speech_replacements: Vec<SpeechReplacement>,
    pub speech_phrase_replacements: Vec<SpeechPhraseReplacement>,
    pub items: Vec<MenuItem>,
    pub item_customizations: HashMap<i64, Vec<CustomizationGroup>>,
}

pub(crate) struct ParsedItemCommand {
    pub item: MenuItem,
    pub quantity: u32,
    pub add: Vec<String>,
    pub remove: Vec<String>,
    pub customization_quantities: BTreeMap<String, u32>,
    pub default_customization_quantities: BTreeMap<String, u32>,
    pub price_delta_cents: i64,
}

pub(crate) enum ParsedOrderCommand {
    Clear,
    Add(ParsedItemCommand),
    Remove(ParsedItemCommand),
    NeedsCustomization(MenuItem, Vec<String>),
    Noop,
}

pub(crate) enum ParsedListCommand {
    Clear,
    Add { name: String, quantity: u32 },
    Remove { name: String, quantity: u32 },
    Noop,
}

pub(crate) fn parse_order(
    text: &str,
    vocabulary: &OrderVocabulary,
    ordered_item_ids: &[i64],
    customization_complete: bool,
) -> ParsedOrderCommand {
    let normalized = strip_transcription_artifacts(text);
    let text = apply_complete_phrase_replacement(&normalized, &vocabulary.speech_phrase_replacements);
    let text = apply_speech_replacements(&text, &vocabulary.speech_replacements);
    let text = normalize_plural_number_quantity(&text);
    let text = strip_leading_fillers(&text);
    let (action, payload) = command(&text, &vocabulary.order_keywords)
        .or_else(|| {
            text.strip_prefix("cancel ")
                .map(|payload| ("remove", payload))
                .or_else(|| text.strip_prefix("adding ").map(|payload| ("add", payload)))
        })
        .unwrap_or(("add", text));
    let payload = payload.strip_prefix("in ").unwrap_or(payload);
    if action == "clear" {
        return ParsedOrderCommand::Clear;
    }
    let removing = action == "remove";

    let numbered_item = {
        let phrase = strip_leading_fillers(payload);
        let (item_phrase, chunks) = split_modifiers(phrase, &vocabulary.modifier_keywords);
        let menu_numbered_item = leading_menu_number(item_phrase)
            .and_then(|item_number| vocabulary.items.iter().find(|item| item.item_number == item_number))
            .filter(|item| !removing || ordered_item_ids.contains(&item.id))
            .map(|item| (item, chunks));
        if let Some(item) = menu_numbered_item {
            Some(item)
        } else if phrase
            .split_once(' ')
            .is_some_and(|(first, _)| first.parse::<u32>().is_ok())
        {
            if let Some(item) = exact_item_match(
                phrase,
                &vocabulary.items,
                &vocabulary.quantity_terms,
                ordered_item_ids,
                removing,
            ) {
                Some((item, Vec::new()))
            } else {
                let (name, chunks) = split_modifiers(phrase, &vocabulary.modifier_keywords);
                exact_item_match(
                    name,
                    &vocabulary.items,
                    &vocabulary.quantity_terms,
                    ordered_item_ids,
                    removing,
                )
                .map(|item| (item, chunks))
            }
        } else {
            None
        }
    };
    let (quantity, payload) = if numbered_item.is_some() {
        (1, payload)
    } else {
        parse_quantity(payload, &vocabulary.quantity_terms)
    };
    let payload = strip_leading_fillers(payload);
    let numbered_item_after_quantity = if numbered_item.is_none() {
        payload
            .strip_prefix('#')
            .unwrap_or(payload)
            .parse::<i64>()
            .ok()
            .and_then(|item_number| vocabulary.items.iter().find(|item| item.item_number == item_number))
            .filter(|item| !removing || ordered_item_ids.contains(&item.id))
    } else {
        None
    };
    let (item, chunks) = if let Some((item, chunks)) = numbered_item {
        (item, chunks)
    } else if let Some(item) = numbered_item_after_quantity {
        (item, Vec::new())
    } else if let Some(item) = find_item(
        payload,
        None,
        &vocabulary.items,
        &vocabulary.quantity_terms,
        ordered_item_ids,
        removing,
    ) {
        (item, Vec::new())
    } else {
        let (name, chunks) = split_modifiers(payload, &vocabulary.modifier_keywords);
        let item = find_item(
            name,
            None,
            &vocabulary.items,
            &vocabulary.quantity_terms,
            ordered_item_ids,
            removing,
        )
        .or_else(|| {
            let (size, name) = parse_size(name, &vocabulary.size_keywords);
            find_item(
                name,
                size.as_deref(),
                &vocabulary.items,
                &vocabulary.quantity_terms,
                ordered_item_ids,
                removing,
            )
        });
        let Some(item) = item else {
            return ParsedOrderCommand::Noop;
        };
        (item, chunks)
    };
    let resolved_modifiers = if let Some(groups) = vocabulary.item_customizations.get(&item.id) {
        if !customization_complete && !removing && chunks.is_empty() {
            return ParsedOrderCommand::NeedsCustomization(
                item.clone(),
                groups.iter().map(|group| group.name.clone()).collect(),
            );
        }
        match resolve_item_modifiers(
            &chunks,
            item,
            groups,
            &vocabulary.menu_modifiers,
            &vocabulary.shared_modifiers,
            !removing,
        ) {
            Ok(Some(modifiers)) => modifiers,
            Ok(None) => return ParsedOrderCommand::Noop,
            Err(missing_groups) => return ParsedOrderCommand::NeedsCustomization(item.clone(), missing_groups),
        }
    } else {
        let Some(modifiers) = resolve_modifiers(&chunks, &vocabulary.menu_modifiers, &vocabulary.shared_modifiers)
        else {
            return ParsedOrderCommand::Noop;
        };
        (modifiers.0, modifiers.1, BTreeMap::new(), BTreeMap::new(), modifiers.2)
    };
    let (add, remove, customization_quantities, default_customization_quantities, price_delta_cents) =
        resolved_modifiers;
    let command = ParsedItemCommand {
        item: item.clone(),
        quantity,
        add,
        remove,
        customization_quantities,
        default_customization_quantities,
        price_delta_cents,
    };
    if action == "remove" {
        ParsedOrderCommand::Remove(command)
    } else {
        ParsedOrderCommand::Add(command)
    }
}

fn normalize_plural_number_quantity(text: &str) -> String {
    let mut words = text.split_whitespace().map(str::to_owned).collect::<Vec<_>>();
    for index in 0..words.len().saturating_sub(2) {
        if words[index] != "to" || words.get(index + 1).map(String::as_str) != Some("number") {
            continue;
        }

        let lead_in = words[..index].join(" ");
        if !matches!(lead_in.as_str(), "i would like" | "i d like" | "i like" | "i want") {
            continue;
        }

        let number_index = index + 2;
        let plural_number = words[number_index]
            .strip_suffix('s')
            .filter(|number| number.parse::<u32>().is_ok())
            .map(str::to_owned);
        let separate_plural = words.get(index + 3).is_some_and(|word| word == "s");
        let number = match (plural_number, separate_plural) {
            (Some(number), _) => number,
            (None, true) if words[number_index].parse::<u32>().is_ok() => words[number_index].clone(),
            _ => continue,
        };

        words[index] = "two".to_owned();
        words[number_index] = number;
        if separate_plural {
            words.remove(index + 3);
        }
        return words.join(" ");
    }

    text.to_owned()
}

pub(crate) fn parse_list(text: &str, keywords: &[Keyword], terms: &[QuantityTerm]) -> ParsedListCommand {
    let text = strip_transcription_artifacts(text);
    let Some((action, payload)) = command(&text, keywords) else {
        return ParsedListCommand::Noop;
    };
    if action == "clear" {
        return ParsedListCommand::Clear;
    }

    let (quantity, name) = parse_quantity(payload, terms);
    let name = strip_leading_fillers(name);
    if name.is_empty() {
        return ParsedListCommand::Noop;
    }

    if action == "remove" {
        ParsedListCommand::Remove {
            name: name.to_owned(),
            quantity,
        }
    } else {
        ParsedListCommand::Add {
            name: name.to_owned(),
            quantity,
        }
    }
}

pub(crate) fn normalize(text: &str) -> String {
    text.to_lowercase()
        .chars()
        .map(|character| {
            if character.is_alphanumeric() || character == '#' {
                character
            } else {
                ' '
            }
        })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn strip_transcription_artifacts(text: &str) -> String {
    let mut words = normalize(text)
        .split_whitespace()
        .map(str::to_owned)
        .collect::<Vec<_>>();
    while words
        .first()
        .is_some_and(|word| matches!(word.as_str(), "silence" | "pause"))
    {
        words.remove(0);
    }
    while words
        .last()
        .is_some_and(|word| matches!(word.as_str(), "silence" | "pause"))
    {
        words.pop();
    }
    while words.len() >= 2 && words[words.len() - 2..] == ["blank", "audio"] {
        words.truncate(words.len() - 2);
    }
    words.join(" ")
}

fn apply_complete_phrase_replacement(text: &str, replacements: &[SpeechPhraseReplacement]) -> String {
    let normalized = normalize(text);
    replacements
        .iter()
        .find(|replacement| {
            let heard_phrase = normalize(&replacement.heard_phrase);
            !heard_phrase.is_empty()
                && heard_phrase == normalized
                && !normalize(&replacement.replacement_phrase).is_empty()
        })
        .map(|replacement| normalize(&replacement.replacement_phrase))
        .unwrap_or(normalized)
}

fn apply_speech_replacements(text: &str, replacements: &[SpeechReplacement]) -> String {
    let words = text.split_whitespace().collect::<Vec<_>>();
    let replacements = replacements
        .iter()
        .filter_map(|replacement| {
            let heard = normalize(&replacement.heard_phrase);
            let replacement = normalize(&replacement.replacement_phrase);
            let heard_words = heard.split_whitespace().map(str::to_owned).collect::<Vec<_>>();
            let replacement_words = replacement.split_whitespace().map(str::to_owned).collect::<Vec<_>>();
            (!heard_words.is_empty() && !replacement_words.is_empty()).then_some((heard_words, replacement_words))
        })
        .collect::<Vec<_>>();

    let mut output = Vec::with_capacity(words.len());
    let mut index = 0;
    while index < words.len() {
        let matched = replacements
            .iter()
            .filter(|(heard, _)| {
                words[index..]
                    .iter()
                    .take(heard.len())
                    .copied()
                    .eq(heard.iter().map(String::as_str))
            })
            .max_by_key(|(heard, _)| heard.len());

        if let Some((heard, replacement)) = matched {
            output.extend(replacement.iter().cloned());
            index += heard.len();
        } else {
            output.push(words[index].to_owned());
            index += 1;
        }
    }

    output.join(" ")
}

fn command<'a>(text: &'a str, keywords: &'a [Keyword]) -> Option<(&'a str, &'a str)> {
    let keyword = keywords
        .iter()
        .filter(|keyword| starts_with_phrase(text, &keyword.phrase))
        .max_by_key(|keyword| normalize(&keyword.phrase).len())?;
    let phrase = normalize(&keyword.phrase);
    Some((&keyword.action, text.strip_prefix(&phrase).unwrap_or("").trim()))
}

fn parse_quantity<'a>(text: &'a str, terms: &[QuantityTerm]) -> (u32, &'a str) {
    if let Some((first, rest)) = text.split_once(' ') {
        if let Ok(quantity) = first.parse::<u32>() {
            return (quantity.max(1), rest.trim());
        }
    } else if let Ok(quantity) = text.parse::<u32>() {
        return (quantity.max(1), "");
    }

    let term = terms
        .iter()
        .filter(|term| starts_with_phrase(text, &term.phrase))
        .max_by_key(|term| normalize(&term.phrase).len());
    match term {
        Some(term) => (
            term.quantity.max(1) as u32,
            text.strip_prefix(&normalize(&term.phrase)).unwrap_or("").trim(),
        ),
        None => (1, text),
    }
}

fn strip_leading_fillers(mut text: &str) -> &str {
    loop {
        let stripped = text
            .strip_prefix("silence ")
            .or_else(|| text.strip_prefix("pause "))
            .or_else(|| text.strip_prefix("okay "))
            .or_else(|| text.strip_prefix("i want "))
            .or_else(|| text.strip_prefix("give me an "))
            .or_else(|| text.strip_prefix("give me a "))
            .or_else(|| text.strip_prefix("give me some "))
            .or_else(|| text.strip_prefix("order of "))
            .or_else(|| text.strip_prefix("of "))
            .or_else(|| text.strip_prefix("the "));
        let Some(rest) = stripped else {
            return text;
        };
        text = rest;
    }
}

fn leading_menu_number(text: &str) -> Option<i64> {
    let explicit_number = text
        .strip_prefix("a number ")
        .or_else(|| text.strip_prefix("number "))
        .or_else(|| text.strip_prefix("no "));
    let number = if let Some(rest) = explicit_number {
        rest.split_whitespace().next()?
    } else if let Some(rest) = text.strip_prefix('#') {
        rest.split_whitespace().next()?
    } else {
        let mut words = text.split_whitespace();
        let number = words.next()?;
        if words.next().is_some() {
            return None;
        }
        number
    };
    number.parse().ok()
}

fn parse_size<'a>(text: &'a str, size_keywords: &[Keyword]) -> (Option<String>, &'a str) {
    for keyword in size_keywords {
        let phrase = normalize(&keyword.phrase);
        if starts_with_phrase(text, &phrase) {
            return (
                Some(keyword.action.clone()),
                text.strip_prefix(&phrase).unwrap_or("").trim(),
            );
        }
        if text.ends_with(&phrase) {
            let start = text.len() - phrase.len();
            if start == 0 || text.as_bytes().get(start - 1) == Some(&b' ') {
                return (Some(keyword.action.clone()), text[..start].trim());
            }
        }
    }
    (None, text)
}

fn split_modifiers<'a>(text: &'a str, modifier_keywords: &[Keyword]) -> (&'a str, Vec<(String, &'a str)>) {
    let mut markers = modifier_keywords
        .iter()
        .filter_map(|keyword| {
            let phrase = normalize(&keyword.phrase);
            let padded_text = format!(" {text} ");
            let padded_phrase = format!(" {phrase} ");
            padded_text.find(&padded_phrase).map(|index| {
                let start = index;
                (start, start + phrase.len(), keyword.action.clone())
            })
        })
        .collect::<Vec<_>>();
    markers.sort_by_key(|marker| marker.0);

    let Some((start, _, _)) = markers.first() else {
        return (text, Vec::new());
    };

    let mut chunks = Vec::new();
    for (index, (_, marker_end, action)) in markers.iter().enumerate() {
        let chunk_end = markers
            .get(index + 1)
            .map_or(text.len(), |next| next.0.saturating_sub(1));
        if let Some(chunk) = text
            .get(*marker_end..chunk_end)
            .map(str::trim)
            .filter(|chunk| !chunk.is_empty())
        {
            chunks.push((action.clone(), chunk));
        }
    }
    (&text[..*start], chunks)
}

fn resolve_modifiers(
    chunks: &[(String, &str)],
    menu_modifiers: &[Modifier],
    shared_modifiers: &[Modifier],
) -> Option<(Vec<String>, Vec<String>, i64)> {
    let mut add = Vec::new();
    let mut remove = Vec::new();

    for (action, chunk) in chunks {
        let phrases = split_modifier_phrases(chunk);
        for phrase in phrases {
            let matched = find_modifier(&phrase, menu_modifiers).or_else(|| find_modifier(&phrase, shared_modifiers));
            let name = matched?;
            let target = if action == "with" { &mut add } else { &mut remove };
            if !target.contains(&name) {
                target.push(name);
            }
        }
    }

    Some((add, remove, 0))
}

fn resolve_item_modifiers(
    chunks: &[(String, &str)],
    item: &MenuItem,
    groups: &[CustomizationGroup],
    menu_modifiers: &[Modifier],
    shared_modifiers: &[Modifier],
    validate_selections: bool,
) -> Result<
    Option<(
        Vec<String>,
        Vec<String>,
        BTreeMap<String, u32>,
        BTreeMap<String, u32>,
        i64,
    )>,
    Vec<String>,
> {
    let mut add = Vec::new();
    let mut remove = Vec::new();
    let default_selections = default_customization_selections(item, groups);
    let default_quantities = default_customization_quantities(item, groups);
    let mut quantities = default_quantities.clone();
    let mut requested_quantities = BTreeMap::new();

    for (action, chunk) in chunks {
        for phrase in split_modifier_phrases(chunk) {
            let (option_phrase, requested_quantity) = split_option_quantity(&phrase);
            if let Some(option) = find_customization_option(&option_phrase, groups) {
                if option.allow_multiple {
                    let minimum = option.min_quantity;
                    let maximum = option.max_quantity;
                    let current = quantities
                        .get(&option.name)
                        .copied()
                        .unwrap_or_else(|| default_quantities.get(&option.name).copied().unwrap_or(minimum));
                    let quantity = if action == "with" {
                        requested_quantity.unwrap_or_else(|| current.saturating_add(1))
                    } else {
                        minimum
                    };
                    if quantity < minimum || quantity > maximum {
                        return Ok(None);
                    }
                    quantities.insert(option.name.clone(), quantity);
                    if !validate_selections {
                        requested_quantities.insert(option.name.clone(), quantity);
                    }
                    continue;
                }

                if action == "with" {
                    if !default_selections
                        .iter()
                        .any(|defaults| defaults.contains(&option.name))
                        && !add.contains(&option.name)
                    {
                        add.push(option.name.clone());
                    }
                } else if !remove.contains(&option.name) {
                    remove.push(option.name.clone());
                }
            } else {
                let Some(modifier) =
                    find_modifier(&phrase, menu_modifiers).or_else(|| find_modifier(&phrase, shared_modifiers))
                else {
                    return Ok(None);
                };
                let target = if action == "with" { &mut add } else { &mut remove };
                if !target.contains(&modifier) {
                    target.push(modifier);
                }
            }
        }
    }

    if validate_selections {
        let mut missing_groups = Vec::new();
        for (index, group) in groups.iter().enumerate() {
            let defaults = default_selections.get(index).map(Vec::as_slice).unwrap_or_default();
            let count = group
                .options
                .iter()
                .filter(|option| {
                    if option.allow_multiple {
                        quantities.get(&option.name).copied().unwrap_or(option.min_quantity) > 0
                    } else {
                        (defaults.contains(&option.name) && !remove.contains(&option.name))
                            || add.contains(&option.name)
                    }
                })
                .count();
            let minimum = if group.required {
                group.min_selections.max(1)
            } else {
                group.min_selections
            };
            if count < minimum {
                missing_groups.push(group.name.clone());
            } else if group.max_selections.is_some_and(|maximum| count > maximum) {
                return Ok(None);
            }
        }
        if !missing_groups.is_empty() {
            return Err(missing_groups);
        }
    }

    let mut customization_quantities = if validate_selections {
        BTreeMap::new()
    } else {
        requested_quantities
    };
    let mut price_delta_cents = 0;
    for (group_index, group) in groups.iter().enumerate() {
        let defaults = default_selections
            .get(group_index)
            .map(Vec::as_slice)
            .unwrap_or_default();
        for option in &group.options {
            if option.allow_multiple {
                let default = default_quantities
                    .get(&option.name)
                    .copied()
                    .unwrap_or(option.min_quantity);
                let quantity = quantities.get(&option.name).copied().unwrap_or(default);
                price_delta_cents += (i64::from(quantity) - i64::from(default)) * option.price_delta_cents;
                if validate_selections && quantity != default {
                    customization_quantities.insert(option.name.clone(), quantity);
                }
                continue;
            }

            let was_selected = defaults.contains(&option.name);
            let is_selected = if add.contains(&option.name) {
                true
            } else if remove.contains(&option.name) {
                false
            } else {
                was_selected
            };
            price_delta_cents += match (was_selected, is_selected) {
                (false, true) => option.price_delta_cents,
                (true, false) => -option.price_delta_cents,
                _ => 0,
            };
        }
    }

    Ok(Some((
        add,
        remove,
        customization_quantities,
        default_quantities,
        price_delta_cents,
    )))
}

fn default_customization_selections(item: &MenuItem, groups: &[CustomizationGroup]) -> Vec<Vec<String>> {
    let mut selections = vec![Vec::new(); groups.len()];
    let Some(toppings) = item.toppings.as_array() else {
        return selections;
    };

    for topping in toppings.iter().filter_map(Value::as_str) {
        let (phrase, quantity) = split_option_quantity(topping);
        let Some(option) = find_customization_option(&phrase, groups) else {
            continue;
        };
        let Some((group_index, _)) = groups
            .iter()
            .enumerate()
            .find(|(_, group)| group.options.iter().any(|candidate| std::ptr::eq(candidate, option)))
        else {
            continue;
        };
        if option.allow_multiple && quantity.unwrap_or(1) == 0 {
            continue;
        }
        if !selections[group_index].contains(&option.name) {
            selections[group_index].push(option.name.clone());
        }
    }

    selections
}

fn default_customization_quantities(item: &MenuItem, groups: &[CustomizationGroup]) -> BTreeMap<String, u32> {
    let mut quantities = groups
        .iter()
        .flat_map(|group| &group.options)
        .filter(|option| option.allow_multiple)
        .map(|option| (option.name.clone(), option.min_quantity))
        .collect::<BTreeMap<_, _>>();
    let Some(toppings) = item.toppings.as_array() else {
        return quantities;
    };

    for topping in toppings.iter().filter_map(Value::as_str) {
        let (phrase, requested_quantity) = split_option_quantity(topping);
        let Some(option) = find_customization_option(&phrase, groups).filter(|option| option.allow_multiple) else {
            continue;
        };
        let quantity = requested_quantity.unwrap_or(1);
        if quantity >= option.min_quantity && quantity <= option.max_quantity {
            quantities
                .entry(option.name.clone())
                .and_modify(|current| *current = (*current).max(quantity))
                .or_insert(quantity);
        }
    }

    quantities
}

fn split_option_quantity(text: &str) -> (String, Option<u32>) {
    let mut words = normalize_match_phrase(text)
        .split_whitespace()
        .map(str::to_owned)
        .collect::<Vec<_>>();
    let mut quantity = None;
    if let Some(first) = words.first().and_then(|word| parse_quantity_word(word)) {
        quantity = Some(first);
        words.remove(0);
    } else if words.len() >= 2 {
        let last = words.len() - 1;
        if matches!(words[last - 1].as_str(), "time" | "times" | "x") {
            quantity = parse_quantity_word(&words[last]);
            words.truncate(last - 1);
        } else if let Some(count) = words[last].strip_prefix('x').and_then(parse_quantity_word) {
            quantity = Some(count);
            words.pop();
        }
    }
    (words.join(" "), quantity)
}

fn parse_quantity_word(word: &str) -> Option<u32> {
    match word {
        "zero" => Some(0),
        "one" => Some(1),
        "two" => Some(2),
        "three" => Some(3),
        "four" => Some(4),
        "five" => Some(5),
        "six" => Some(6),
        "seven" => Some(7),
        "eight" => Some(8),
        "nine" => Some(9),
        "ten" => Some(10),
        _ => word.parse().ok(),
    }
}

fn split_modifier_phrases(text: &str) -> Vec<String> {
    normalize(text)
        .split(" and ")
        .map(str::trim)
        .filter(|phrase| !phrase.is_empty())
        .map(str::to_owned)
        .collect()
}

fn find_modifier(phrase: &str, modifiers: &[Modifier]) -> Option<String> {
    let phrase = normalize_match_phrase(phrase);
    let candidates = modifiers
        .iter()
        .filter_map(|modifier| {
            let aliases = modifier
                .aliases
                .as_array()?
                .iter()
                .filter_map(Value::as_str)
                .chain(std::iter::once(modifier.name.as_str()))
                .map(normalize_match_phrase)
                .collect::<Vec<_>>();
            let score = aliases.iter().map(|alias| phrase_distance(&phrase, alias)).min()?;
            Some((modifier.name.as_str(), score))
        })
        .collect::<Vec<_>>();
    best_modifier_name(&phrase, candidates)
}

fn find_customization_option<'a>(phrase: &str, groups: &'a [CustomizationGroup]) -> Option<&'a CustomizationOption> {
    let phrase = normalize_match_phrase(phrase);
    let candidates = groups
        .iter()
        .flat_map(|group| group.options.iter())
        .filter_map(|option| {
            let score = option
                .aliases
                .iter()
                .map(|alias| normalize_match_phrase(alias))
                .chain(std::iter::once(normalize_match_phrase(&option.name)))
                .map(|alias| phrase_distance(&phrase, &alias))
                .min()?;
            Some((option, score))
        })
        .collect::<Vec<_>>();
    best_modifier_option(&phrase, candidates)
}

fn best_modifier_name(phrase: &str, candidates: Vec<(&str, usize)>) -> Option<String> {
    let max_distance = match phrase.chars().count() {
        0..=4 => 0,
        5..=8 => 1,
        _ => 2,
    };
    let best_score = candidates
        .iter()
        .map(|(_, score)| *score)
        .filter(|score| *score <= max_distance)
        .min()?;
    let best = candidates
        .iter()
        .filter(|(_, score)| *score == best_score)
        .map(|(name, _)| *name)
        .collect::<Vec<_>>();
    let first = *best.first()?;
    best.iter()
        .all(|name| normalize(name) == normalize(first))
        .then(|| first.to_owned())
}

fn best_modifier_option<'a>(
    phrase: &str,
    candidates: Vec<(&'a CustomizationOption, usize)>,
) -> Option<&'a CustomizationOption> {
    let max_distance = match phrase.chars().count() {
        0..=4 => 0,
        5..=8 => 1,
        _ => 2,
    };
    let best_score = candidates
        .iter()
        .map(|(_, score)| *score)
        .filter(|score| *score <= max_distance)
        .min()?;
    let best = candidates
        .iter()
        .filter(|(_, score)| *score == best_score)
        .map(|(option, _)| *option)
        .collect::<Vec<_>>();
    let first = *best.first()?;
    best.iter()
        .all(|option| normalize(&option.name) == normalize(&first.name))
        .then_some(first)
}

fn exact_item_match<'a>(
    spoken: &str,
    items: &'a [MenuItem],
    terms: &[QuantityTerm],
    ordered_item_ids: &[i64],
    removing: bool,
) -> Option<&'a MenuItem> {
    let spoken = normalize_item_phrase(spoken, terms);
    let exact_matches = items
        .iter()
        .filter(|item| !removing || ordered_item_ids.contains(&item.id))
        .filter(|item| item_match_score(item, &spoken, terms) == Some(0))
        .collect::<Vec<_>>();
    if matches_multiple_item_names(&exact_matches) {
        return None;
    }

    exact_matches
        .iter()
        .copied()
        .find(|item| item.size.as_deref().map(normalize).as_deref() == Some("regular"))
        .or_else(|| exact_matches.iter().copied().find(|item| item.size.is_none()))
        .or_else(|| exact_matches.first().copied())
}

fn find_item<'a>(
    spoken: &str,
    size: Option<&str>,
    items: &'a [MenuItem],
    terms: &[QuantityTerm],
    ordered_item_ids: &[i64],
    removing: bool,
) -> Option<&'a MenuItem> {
    let spoken = normalize_item_phrase(spoken, terms);
    let exact_matches = items
        .iter()
        .filter(|item| !removing || ordered_item_ids.contains(&item.id))
        .filter(|item| size.is_none_or(|size| item.size.as_deref().map(normalize).as_deref() == Some(size)))
        .filter(|item| item_match_score(item, &spoken, terms) == Some(0))
        .collect::<Vec<_>>();
    if matches_multiple_item_names(&exact_matches) {
        return None;
    }

    if let Some(size) = size {
        if let Some(item) = exact_matches
            .into_iter()
            .find(|item| item.size.as_deref().map(normalize).as_deref() == Some(size))
        {
            return Some(item);
        }
        if removing {
            if let Some(item) = partial_item_match(&spoken, Some(size), items, terms, ordered_item_ids) {
                return Some(item);
            }
        }
        return fuzzy_item_match(&spoken, size, items, terms, ordered_item_ids, removing);
    }

    let exact_match = exact_matches
        .iter()
        .copied()
        .find(|item| item.size.as_deref().map(normalize).as_deref() == Some("regular"))
        .or_else(|| exact_matches.iter().copied().find(|item| item.size.is_none()))
        .or_else(|| exact_matches.first().copied());
    if exact_match.is_some() {
        return exact_match;
    }
    if removing {
        if let Some(item) = partial_item_match(&spoken, None, items, terms, ordered_item_ids) {
            return Some(item);
        }
    }
    fuzzy_item_match(&spoken, "", items, terms, ordered_item_ids, removing)
}

fn partial_item_match<'a>(
    spoken: &str,
    size: Option<&str>,
    items: &'a [MenuItem],
    terms: &[QuantityTerm],
    ordered_item_ids: &[i64],
) -> Option<&'a MenuItem> {
    if spoken.chars().count() < 4 {
        return None;
    }

    let matches = items
        .iter()
        .filter(|item| ordered_item_ids.contains(&item.id))
        .filter(|item| size.is_none_or(|size| item.size.as_deref().map(normalize).as_deref() == Some(size)))
        .filter(|item| item_contains_phrase(item, spoken, terms))
        .collect::<Vec<_>>();
    if matches_multiple_item_names(&matches) {
        return None;
    }

    if size.is_none() {
        if let Some(item) = matches
            .iter()
            .find(|item| item.size.as_deref().map(normalize).as_deref() == Some("regular"))
        {
            return Some(item);
        }
        if let Some(item) = matches.iter().find(|item| item.size.is_none()) {
            return Some(item);
        }
    }

    (matches.len() == 1).then(|| matches[0])
}

fn item_contains_phrase(item: &MenuItem, spoken: &str, terms: &[QuantityTerm]) -> bool {
    let spoken_words = spoken.split_whitespace().collect::<Vec<_>>();
    std::iter::once(item.name.as_str())
        .chain(item.aliases.as_array().into_iter().flatten().filter_map(Value::as_str))
        .map(|alias| normalize_item_phrase(alias, terms))
        .any(|alias| {
            alias
                .split_whitespace()
                .collect::<Vec<_>>()
                .windows(spoken_words.len())
                .any(|words| words == spoken_words)
        })
}

fn fuzzy_item_match<'a>(
    spoken: &str,
    size: &str,
    items: &'a [MenuItem],
    terms: &[QuantityTerm],
    ordered_item_ids: &[i64],
    removing: bool,
) -> Option<&'a MenuItem> {
    let max_distance = if removing {
        match spoken.chars().count() {
            0..=4 => 0,
            length => (length / 3).clamp(2, 6),
        }
    } else {
        match spoken.chars().count() {
            0..=4 => 0,
            5..=8 => 1,
            9..=14 => 2,
            _ => 3,
        }
    };
    if max_distance == 0 {
        return None;
    }

    let mut matches = items
        .iter()
        .filter(|item| !removing || ordered_item_ids.contains(&item.id))
        .filter(|item| size.is_empty() || item.size.as_deref().map(normalize).as_deref() == Some(size))
        .filter_map(|item| {
            item_match_score(item, spoken, terms)
                .filter(|score| *score <= max_distance)
                .map(|score| (item, score))
        })
        .collect::<Vec<_>>();
    let best_score = matches.iter().map(|(_, score)| *score).min()?;
    matches.retain(|(_, score)| *score == best_score);
    if matches
        .iter()
        .any(|(item, _)| normalize(&item.name) != normalize(&matches[0].0.name))
    {
        return None;
    }

    if size.is_empty() {
        if let Some(item) = matches
            .iter()
            .find(|(item, _)| item.size.as_deref().map(normalize).as_deref() == Some("regular"))
        {
            return Some(item.0);
        }
        if let Some(item) = matches.iter().find(|(item, _)| item.size.is_none()) {
            return Some(item.0);
        }
    }

    (matches.len() == 1).then(|| matches[0].0)
}

fn matches_multiple_item_names(items: &[&MenuItem]) -> bool {
    items
        .first()
        .is_some_and(|first| items.iter().any(|item| normalize(&item.name) != normalize(&first.name)))
}

fn item_match_score(item: &MenuItem, spoken: &str, terms: &[QuantityTerm]) -> Option<usize> {
    std::iter::once(item.name.as_str())
        .chain(item.aliases.as_array().into_iter().flatten().filter_map(Value::as_str))
        .map(|alias| normalize_item_phrase(alias, terms))
        .filter(|alias| !alias.is_empty())
        .map(|alias| phrase_distance(spoken, &alias))
        .min()
}

fn phrase_distance(spoken: &str, alias: &str) -> usize {
    if spoken == alias {
        return 0;
    }

    let spoken_words = spoken.split_whitespace().collect::<Vec<_>>();
    let alias_words = alias.split_whitespace().collect::<Vec<_>>();
    let mut sorted_spoken_words = spoken_words.clone();
    let mut sorted_alias_words = alias_words.clone();
    sorted_spoken_words.sort_unstable();
    sorted_alias_words.sort_unstable();
    if sorted_spoken_words == sorted_alias_words {
        return 1;
    }
    if spoken_words.len() > 1 && spoken_words.iter().all(|word| alias_words.contains(word)) {
        return 1;
    }

    let mut best = levenshtein(spoken, alias);
    for size in alias_words.len().saturating_sub(1).max(1)..=spoken_words.len().min(alias_words.len() + 1) {
        for start in 0..=spoken_words.len().saturating_sub(size) {
            best = best.min(levenshtein(&spoken_words[start..start + size].join(" "), alias) + 1);
        }
    }
    best
}

fn normalize_item_phrase(text: &str, terms: &[QuantityTerm]) -> String {
    let words = normalize(text)
        .split_whitespace()
        .map(singularize)
        .filter(|word| !matches!(word.as_str(), "and" | "with"))
        .collect::<Vec<_>>();
    let number_words = match words.as_slice() {
        [number] if number.starts_with('#') => number.strip_prefix('#').unwrap_or("").to_owned(),
        [prefix, rest @ ..] if (prefix == "number" || prefix == "no") && !rest.is_empty() => rest.join(" "),
        _ => return words.join(" "),
    };
    let number_words = number_words.strip_suffix(" s").unwrap_or(&number_words);
    let number_words = number_words.strip_prefix('#').unwrap_or(number_words);
    let number_words = number_words.strip_prefix("of ").unwrap_or(number_words);

    if let Ok(number) = number_words.parse::<i64>() {
        return format!("number {number}");
    }
    if let Some(term) = terms
        .iter()
        .find(|term| normalize_match_phrase(&term.phrase) == number_words)
    {
        return format!("number {}", term.quantity);
    }

    words.join(" ")
}

fn normalize_match_phrase(text: &str) -> String {
    normalize(text)
        .split_whitespace()
        .map(singularize)
        .collect::<Vec<_>>()
        .join(" ")
}

fn singularize(word: &str) -> String {
    if word.len() > 4 && word.ends_with("ies") {
        format!("{}y", &word[..word.len() - 3])
    } else if word.len() > 4
        && (word.ends_with("oes")
            || ["ches", "shes", "xes", "zes"]
                .iter()
                .any(|suffix| word.ends_with(suffix)))
    {
        word[..word.len() - 2].to_owned()
    } else if word.len() > 3 && word.ends_with('s') && !word.ends_with("ss") {
        word[..word.len() - 1].to_owned()
    } else {
        word.to_owned()
    }
}

fn levenshtein(left: &str, right: &str) -> usize {
    let right = right.chars().collect::<Vec<_>>();
    let mut previous = (0..=right.len()).collect::<Vec<_>>();

    for (row, left_char) in left.chars().enumerate() {
        let mut current = vec![row + 1; right.len() + 1];
        for (column, right_char) in right.iter().enumerate() {
            current[column + 1] = (previous[column + 1] + 1)
                .min(current[column] + 1)
                .min(previous[column] + usize::from(left_char != *right_char));
        }
        previous = current;
    }

    previous[right.len()]
}

fn starts_with_phrase(text: &str, phrase: &str) -> bool {
    let phrase = normalize(phrase);
    text == phrase || text.strip_prefix(&phrase).is_some_and(|rest| rest.starts_with(' '))
}
