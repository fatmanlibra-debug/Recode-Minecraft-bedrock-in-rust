package com.example.rustvoxelsandbox;

import com.google.androidgamesdk.GameActivity;

public class MainActivity extends GameActivity {
    static {
        System.loadLibrary("bedrock_rust_engine");
    }
}
