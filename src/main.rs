use std::fs;

use raylib::prelude::*;

const SCREEN_WIDTH: i32 = 800;
const SCREEN_HEIGHT: i32 = 450;

struct Audio<'a> {
    songs: Vec<Music<'a>>,
    sound_effects: Vec<Sound<'a>>,
}

impl<'a> Audio<'a> {
    fn new(songs: Vec<Music<'a>>, sound_effects: Vec<Sound<'a>>) -> Self {
        Audio {
            songs,
            sound_effects,
        }
    }

    fn play_song(&mut self, index: usize) {
        if index >= self.songs.len() {
            return;
        }
        self.songs[index].play_stream();
    }

    fn stop_song(&mut self, index: usize) {
        if index >= self.songs.len() {
            return;
        }
        self.songs[index].stop_stream();
    }

    fn update_song_stream_data(&mut self, index: usize) {
        if index >= self.songs.len() {
            return;
        }
        self.songs[index].update_stream();
    }

    fn play_sound_effect(&mut self, index: usize) {
        if index >= self.sound_effects.len() {
            return;
        }
        self.sound_effects[index].play();
    }

}

pub fn load_songs(rl_audio: &RaylibAudio) -> Vec<Music<'_>> {
    let mut songs: std::vec::Vec<raylib::prelude::Music<'_>> = vec![];

    // get all the files in path
    let path = "assets/music";
    let files = fs::read_dir(path).unwrap();

    for file in files {
        let file = match file {
            Ok(file) => file,
            Err(e) => {
                panic!("Error reading file: {:?}", e);
            }
        };
        let path = file.path();
        let path = path.to_str().unwrap();
        let music = match rl_audio.new_music(path) {
            Ok(music) => music,
            Err(e) => {
                panic!("Error loading music: {:?}", e);
            }
        };
        songs.push(music);
    }

    songs
}

pub fn load_sound_effects(rl_audio: &RaylibAudio) -> Vec<Sound<'_>> {
    let mut sound_effects: std::vec::Vec<raylib::prelude::Sound<'_>> = vec![];

    // get all the files in path
    let path = "assets/sound_effects";
    let files = fs::read_dir(path).unwrap();

    for file in files {
        let file = match file {
            Ok(file) => file,
            Err(e) => {
                panic!("Error reading file: {:?}", e);
            }
        };
        let path = file.path();
        let path = path.to_str().unwrap();
        let sound = match rl_audio.new_sound(path) {
            Ok(sound) => sound,
            Err(e) => {
                panic!("Error loading sound effect: {:?}", e);
            }
        };
        sound_effects.push(sound);
    }

    sound_effects
}

fn main() {
    let (mut rl, rlt) = raylib::init().title("audio-raylib5").build();

    rl.set_window_title(&rlt, "audio-raylib5");
    rl.set_window_size(SCREEN_WIDTH, SCREEN_HEIGHT);
    let monitor = 0;
    let screen_width = unsafe { raylib::ffi::GetMonitorWidth(monitor) };
    let screen_height = unsafe { raylib::ffi::GetMonitorHeight(monitor) };
    let window_x = (screen_width - SCREEN_WIDTH) / 2;
    let window_y = (screen_height - SCREEN_HEIGHT) / 2;
    rl.set_window_position(window_x, window_y);

    let mut rl_audio = match RaylibAudio::init_audio_device() {
        Ok(rl_audio) => rl_audio,
        Err(e) => {
            panic!("Error initializing audio device: {:?}", e);
        }
    };

    let mut volume = rl_audio.get_master_volume();

    let songs = load_songs(&rl_audio);
    let sound_effects = load_sound_effects(&rl_audio);
    let mut audio = Audio::new(songs, sound_effects);

    let mut index = 0;
    audio.play_song(index);

    rl.set_target_fps(60);
    while !rl.window_should_close() {
        audio.update_song_stream_data(index);

        if rl.is_key_pressed(raylib::consts::KeyboardKey::KEY_SPACE) {
            audio.stop_song(index);
            audio.play_song(index);
        }

        if rl.is_key_pressed(raylib::consts::KeyboardKey::KEY_RIGHT) {
            audio.stop_song(index);
            index += 1;
            if index >= audio.songs.len() {
                index = 0;
            }
            audio.play_song(index);
        }

        if rl.is_key_pressed(raylib::consts::KeyboardKey::KEY_UP) {
            volume += 0.1;
            if volume > 1.0 {
                volume = 1.0;
            }
            rl_audio.set_master_volume(volume + 0.1);
        }

        if rl.is_key_pressed(raylib::consts::KeyboardKey::KEY_DOWN) {
            volume -= 0.1;
            if volume < 0.0 {
                volume = 0.0;
            }
            rl_audio.set_master_volume(volume);
        }

        // press q, w, e, r to play sound effects 0, 1, 2, 3 respectively
        if rl.is_key_pressed(raylib::consts::KeyboardKey::KEY_Q) {
            audio.play_sound_effect(0);
        }
        if rl.is_key_pressed(raylib::consts::KeyboardKey::KEY_W) {
            audio.play_sound_effect(1);
        }
        if rl.is_key_pressed(raylib::consts::KeyboardKey::KEY_E) {
            audio.play_sound_effect(2);
        }
        if rl.is_key_pressed(raylib::consts::KeyboardKey::KEY_R) {
            audio.play_sound_effect(3);
        }

        let mut d = rl.begin_drawing(&rlt);

        d.clear_background(Color::RAYWHITE);
    }
}
