use crate::canvas::Canvas;
use crate::direction::Direction;

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
struct Block(u32, u32);

#[derive(Debug)]
pub struct Snake {
    head: Block,
    tail: Vec<Block>,
    food: Block,
    direction: Option<Direction>,
    next_direction: Option<Direction>,
    last_direction: Direction,
    pub score: u32,
}

impl Snake {
    pub fn new(width: u32, height: u32) -> Self {
        // Safe fallback if width/height is 0
        let w = if width == 0 { 1 } else { width };
        let h = if height == 0 { 1 } else { height };

        let head_x = w / 2;
        let head_y = h / 2;
        let head = Block(head_x, head_y);
        
        let mut tail = Vec::new();
        // Initial length of 3 (1 head + 2 tail)
        tail.push(Block(head_x.wrapping_sub(1) % w, head_y));
        tail.push(Block(head_x.wrapping_sub(2) % w, head_y));

        let food = Block(w / 3, h / 3);

        Self {
            head,
            tail,
            food,
            direction: None,
            next_direction: None,
            last_direction: Direction::Right,
            score: 0,
        }
    }

    pub fn change_direction(&mut self, direction: Direction) {
        if !self.last_direction.opposite(direction) && self.direction.is_none() {
            self.direction = Some(direction);
        } else if self
            .direction
            .iter()
            .all(|d| !d.opposite(direction))
        {
            self.next_direction = Some(direction);
        }
    }

    pub fn update(&mut self, width: u32, height: u32) {
        let w = if width == 0 { 1 } else { width };
        let h = if height == 0 { 1 } else { height };

        let direction = self.direction.unwrap_or(self.last_direction);
        self.last_direction = direction;

        let new_head = match direction {
            Direction::Up => Block(self.head.0 % w, (self.head.1 % h).wrapping_sub(1) % h),
            Direction::Down => Block(self.head.0 % w, (self.head.1 % h + 1) % h),
            Direction::Right => Block((self.head.0 % w + 1) % w, self.head.1 % h),
            Direction::Left => Block((self.head.0 % w).wrapping_sub(1) % w, self.head.1 % h),
        };

        // Move the snake forward
        self.tail.insert(0, self.head);
        let last_end = self.tail.pop();

        // Self-collision: reset the game
        if self.tail.contains(&new_head) {
            *self = Snake::new(w, h);
            return;
        }

        self.head = new_head;

        // Eating food
        if self.head == self.food {
            self.score += 1;

            if let Some(b) = last_end {
                self.tail.push(b);
            }

            let mut fx = (js_sys::Math::random() * w as f64).floor() as u32;
            let mut fy = (js_sys::Math::random() * h as f64).floor() as u32;

            while self.head == Block(fx, fy) || self.tail.contains(&Block(fx, fy)) {
                fx = (js_sys::Math::random() * w as f64).floor() as u32;
                fy = (js_sys::Math::random() * h as f64).floor() as u32;
            }
            self.food = Block(fx, fy);
        }

        self.direction = self.next_direction.take();
    }

    pub fn draw(&self, canvas: &Canvas) {
        canvas.clear_all();

        // Draw food
        canvas.draw_apple(self.food.0, self.food.1);

        // Draw tail
        for &Block(x, y) in &self.tail {
            canvas.draw_snake_body(x, y, "#2ecc71"); // Bright green for body
        }

        // Draw head
        canvas.draw_snake_head(self.head.0, self.head.1, "#27ae60", self.last_direction); // Darker green for head

        // Draw score
        canvas.draw_text(&format!("Score: {}", self.score), 20.0, 40.0, "white");
    }
}
