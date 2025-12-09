use crate::model::Product;
use crate::configuration::Settings;

pub fn fetch_products(_settings: &Settings) -> Vec<Product> {
    vec![
        Product {
            id: 1,
            name: "Google Pixel 10 256GB - Indigo - Unlocked Android Smartphone with Gemini".to_string(),
            price: 1229.99,
            description: "Google Pixel 10 keeps you one step ahead, even on your busiest days. Breeze through heavy workloads and multitasking thanks to its powerful Tensor G5 chip, advanced AI, and 12GB RAM. You can read comfortably and switch apps smoothly on its bright 6.3-inch 120Hz Actua display. Plus, with a battery that lasts for days, you’re always ready to tackle what’s next.".to_string(),
            image: "/pixel10.jpg".to_string()
        },
        Product {
            id: 2,
            name: "Apple MacBook Air 13.3 w/ Touch ID (Fall 2020) - Space Grey (Apple M1 Chip / 256GB SSD / 8GB RAM) - En - Open Box".to_string(),
            price: 999.99,
            description: "Apple’s thinnest and lightest notebook gets supercharged with the Apple M1 chip. Tackle your projects with the blazing-fast 8-core CPU. Take graphics-intensive apps and games to the next level with a 7-core GPU. Accelerate machine-learning tasks with the 16-core Neural Engine.".to_string(),
            image: "/macbookair.jpg".to_string()
        },
        Product {
            id: 3,
            name: "Apple AirPods Pro 2 Noise Cancelling True Wireless Earbuds with USB-C MagSafe Charging Case".to_string(),
            price: 229.00,
            description: "AirPods Pro have been re-engineered to deliver up to 2x more Active Noise Cancellation. Adaptive Transparency filters external noise, while Personalized Spatial Audio immerses you in sound. A single charge delivers up to 6 hours of battery life and Touch control lets you easily adjust volume with a swipe. The revamped MagSafe Charging Case is a marvel on its own with Precision Finding, built-in speaker and lanyard loop.".to_string(),
            image: "/airpods.jpg".to_string()
        },
        Product {
            id: 4,
            name: "Apple iPad 10.9 64GB with Wi-Fi 6 (10th Generation) - Silver".to_string(),
            price: 379.99,
            description: "The Apple iPad 10th Generation is colourfully reimagined to be more capable, more intuitive, and even more fun. With a new all‑screen design, 10.9-inch Liquid Retina display, and four gorgeous colours, iPad delivers a powerful way to get things done, create, and stay connected. Add on essential accessories designed just for iPad and enjoy endless versatility for everything you love to do.".to_string(),
            image: "/ipad.jpg".to_string()
        },
        Product {
            id: 5,
            name: "Samsung Galaxy A16 5G 128GB - Blue Black - Unlocked".to_string(),
            price: 199.99,
            description: "Transform the way you connect, stream, and capture with the Samsung Galaxy A16 5G smartphone. It features an expansive 6.7-inch display that lets you enjoy your favourite shows in stunning detail. The triple-lens camera ensures you get picture-perfect shots every time. A super fast charging battery keeps you powered throughout the day.".to_string(),
            image: "/a16.jpg".to_string()
        },
        Product {
            id: 6,
            name: "Samsung 55 U8200F Series 4K UHD HDR LED Tizen OS Smart TV (UN55U8200FFXZC) - 2025".to_string(),
            price: 579.99,
            description: "Elevate your home entertainment with the Samsung Tizen OS smart TV. Featuring stunning 4K ultra HD resolution and HDR technology, it delivers vibrant, lifelike images with remarkable clarity. The 60Hz refresh rate combined with Motion Xcelerator technology ensures smooth, fluid visuals. The built-in speakers provide rich, immersive sound.".to_string(),
            image: "/samsungtv.jpg".to_string()
        },
        Product {
            id: 7,
            name: "PlayStation 5 Pro Console".to_string(),
            price: 829.99,
            description: "With the PlayStation 5 Pro console, game creators can enhance their games with features like advanced ray tracing, super sharp image clarity for your 4K TV, and high frame rate gameplay. That means you get to play PS5 games with the most impressive visuals ever possible on a PlayStation console. Your favourite games will be ready and waiting for you to jump right in for your next adventure. The vertical stand is sold separately.".to_string(),
            image: "/ps5.jpg".to_string()
        },
        Product {
            id: 8,
            name: "Ray-Ban | Meta Wayfarer (Gen 1) Glasses with AI, Photo, Video, Audio & Messaging - Matte Black/Polarized Gradient Graphite".to_string(),
            price: 306.99,
            description: "The Ray-Ban Meta Wayfarer glasses combine iconic design with cutting-edge technology. Livestream your POV to Instagram or Facebook, take hands-free calls, and get real-time answers from Meta AI. With built-in translation, discreet audio, and a powerful camera, these glasses are designed to help you capture, share, and navigate life on the go.".to_string(),
            image: "/rayban.jpg".to_string()
        },
        Product {
            id: 9,
            name: "Garmin vivoactive 5 42mm Bluetooth Smartwatch - Ivory".to_string(),
            price: 279.99,
            description: "Get a better health and wellness snapshot with the Garmin vivoactive 5 42mm GPS watch. This on-wrist coach offers a built-in heart rate monitor and other trackers that will help you better understand your body and meet your fitness goals. It has a bright display and extended battery life for effortless everyday use.".to_string(),
            image: "/garmin.jpg".to_string()
        },
        Product {
            id: 10,
            name: "Acer Nitro N50 Gaming PC - Black/Red (Intel Core i5-14400F/16GB RAM/512GB SSD/GeForce RTX 3050/Win11)".to_string(),
            price: 899.99,
            description: "Unleash incredible gaming power with the Acer Nitro N50 gaming PC. Featuring an Intel Corei5 14400F processor and 16GB of RAM, it delivers blazing-fast performance.The 512GB solid state drive and NVIDA GeForce RTX 3050 graphics card offer stunning visuals. This PC features VR capability for exceptional virtual gaming experience.".to_string(),
            image: "/acernitro.jpg".to_string()
        }
    ]
}