use std::collections::HashMap;

use glam::IVec2;
use itertools::Itertools;
use nom::{
    IResult, Parser,
    branch::alt,
    character::complete::{self, line_ending},
    combinator::{self, iterator, opt},
    multi::separated_list1,
    sequence::preceded,
};
use nom_locate::{LocatedSpan, position};
use pathfinding::directed::dijkstra::dijkstra;
use tracing::info;

#[tracing::instrument(skip(input))]
pub fn process(input: &str) -> miette::Result<String> {
    let (_input, grids) = combinator::complete(boards)
        .parse(input.into())
        .unwrap();
    dbg!(grids.len());
    let total_cost = grids
        .iter()
        .enumerate()
        .map(|(grid_id, grid)| {
            dbg!(grid_id);
            let robots = grid
                .iter()
                .filter_map(|(pos, item)| {
                    matches!(item, Item::Robot)
                        .then_some(pos)
                })
                .copied()
                .collect::<Vec<IVec2>>();
            let shelters = grid
                .iter()
                .filter_map(|(pos, item)| {
                    matches!(item, Item::Shelter)
                        .then_some(pos)
                })
                .collect::<Vec<&IVec2>>();
            info!(?robots);

            let result =
                dijkstra(
                    &robots,
                    |current| {
                        [
                        IVec2::X,
                        IVec2::NEG_X,
                        IVec2::Y,
                        IVec2::NEG_Y,
                    ]
                    .iter()
                    .map(|offset| {
                        // for each robot in current, find next pos
                        let next_set = current
                            .iter()
                            .map(|r| {
                                let next = *r + offset;
                                match grid
                                    .get(&next)
                                    .unwrap()
                                {
                                    Item::Path => next,
                                    Item::Crystal => *r,
                                    Item::Robot => next,
                                    Item::Shelter => next,
                                }
                            })
                            .collect::<Vec<IVec2>>();
                        (next_set, 1)
                    }).collect::<Vec<(Vec<IVec2>, usize)>>()
                    },
                    |possible_ends| {
                        possible_ends.iter().all(|end| {
                            shelters.contains(&end)
                        })
                    },
                );
            result.unwrap().1 as usize
        })
        .product::<usize>();
    Ok(total_cost.to_string())
}
fn print_grid(items: &HashMap<IVec2, Item>) {
    println!("");
    let max_x = items
        .keys()
        .map(|IVec2 { x, y: _ }| x)
        .max()
        .unwrap()
        + 1;
    let max_y = items
        .keys()
        .map(|IVec2 { x: _, y }| y)
        .max()
        .unwrap()
        + 1;
    for y in 0..max_y {
        for x in 0..max_x {
            print!(
                "{}",
                items.get(&IVec2::new(x, y)).unwrap()
            );
        }
        print!("\n");
    }
    println!("");
}

#[derive(Debug)]
enum Item {
    Path,
    Crystal,
    Robot,
    Shelter,
}
impl std::fmt::Display for Item {
    fn fmt(
        &self,
        f: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        let c = match self {
            Item::Path => '.',
            Item::Crystal => '#',
            Item::Robot => '@',
            Item::Shelter => 'S',
        };
        use std::fmt::Write;
        f.write_char(c)
    }
}
type Span<'a> = LocatedSpan<&'a str>;

fn boards(
    input: Span,
) -> IResult<Span, Vec<HashMap<IVec2, Item>>> {
    separated_list1((line_ending, line_ending), board)
        .parse(input)
}
fn board(
    input: Span,
) -> IResult<Span, HashMap<IVec2, Item>> {
    let mut it = iterator(
        // reset the line index/y-index
        Span::new(*input.fragment()),
        preceded(
            opt(line_ending),
            (
                position.map(|span: Span| IVec2 {
                    x: span.get_column() as i32 - 1,
                    y: span.location_line() as i32 - 1,
                }),
                item,
            ),
        ),
    );

    let traces =
        it.by_ref().collect::<HashMap<IVec2, Item>>();
    let res: IResult<_, _> = it.finish();

    Ok((res?.0, traces))
}

fn item(input: Span) -> IResult<Span, Item> {
    alt((
        complete::char('.').map(|_| Item::Path),
        complete::char('#').map(|_| Item::Crystal),
        complete::char('@').map(|_| Item::Robot),
        complete::char('S').map(|_| Item::Shelter),
    ))
    .parse(input)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_log::test]
    fn test_process() -> miette::Result<()> {
        let input = "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";
        assert_eq!("11424", process(input)?);
        Ok(())
    }
}
