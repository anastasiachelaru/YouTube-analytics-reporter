use anyhow::Result;
use chrono::{DateTime, Utc};
use reqwest::blocking::Client;
use serde::Deserialize;
use std::env;
use std::fs::File;
use std::io::Write;

#[derive(Deserialize, Debug)]
struct ChannelData {
    items: Vec<Item>,
}

#[derive(Deserialize, Debug)]
struct Item {
    snippet: Snippet,
    statistics: Statistics,
}

#[derive(Deserialize, Debug)]
struct Snippet {
    title: String,
    #[serde(rename = "publishedAt")]
    published_date: String,
}

#[derive(Deserialize, Debug)]
struct Statistics {
    #[serde(rename = "viewCount")]
    view_count: String,
    #[serde(rename = "subscriberCount")]
    subscriber_count: String,
    #[serde(rename = "videoCount")]
    video_count: String,
}
// pt informatii despre chanel list

#[derive(Deserialize, Debug)]
struct VideoList {
    items: Vec<VideoItem>,
}
#[derive(Deserialize, Debug)]
struct VideoItem {
    id: VideoId,
}

#[derive(Deserialize, Debug)]

struct VideoId {
    #[serde(rename = "videoId")]
    video_id: String,
}
//pt informatii despre video
#[derive(Deserialize, Debug, Clone)]
struct VideosData {
    items: Vec<Video>,
}

#[derive(Deserialize, Debug, Clone)]
struct Video {
    snippet: Snippet2,
    statistics: Statistics2,
}
#[derive(Deserialize, Debug, Clone)]
struct Snippet2 {
    title: String,
}
#[derive(Deserialize, Debug, Clone)]
struct Statistics2 {
    #[serde(rename = "likeCount")]
    like_count: u128,
    #[serde(rename = "commentCount")]
    comment_count: u128,
    #[serde(rename = "viewCount")]
    view_count: u128,
}

fn main() -> Result<()> {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: my_tool <channel_id>");
        return Ok(());
    }
    if args[1] == "--help" {
        eprintln!("Introduce a channel_id");
        return Ok(());
    }
    let api_key = "AIzaSyA6a65DlIQFyTvxM6ze7JlMgGrE1ZQK-_w";
    // let channel_id = "UCQxsahIsaO7_nDwVlFRMQiA";
    let channel_id = &args[1];
    let url = format!(
        "https://www.googleapis.com/youtube/v3/channels?part=snippet,statistics&id={}&key={}",
        channel_id, api_key
    );

    let mut file = File::create("raport.html")?;

    let client = Client::new();
    let response = client.get(&url).send()?;
    let data: ChannelData = response.json()?;

    let channel: &Item = &data.items[0];
    let view_count: u128 = channel.statistics.view_count.parse()?;
    let subscriber_count: u128 = channel.statistics.subscriber_count.parse()?;
    let video_count: u128 = channel.statistics.video_count.parse()?;

    let content = format!(
        r#"
    <!DOCTYPE html>
    <html>
    <head>
        <meta charset="UTF-8">
        <title> YouTube Chanel Raport</title>
        <style>
            body {{ font-family: Arial, sans-serif; }}
            table {{ border-collapse: collapse; width: 80%; }}
            th, td {{ border: 1px solid #ddd; padding: 8px; }}
            th {{ background-color: #f2f2f2; }}
        </style>
    </head>
    <body>
    <h2> Chanel Information </h2>
    <ul>
     <li>Chanel name : {} </li>
     <li> Total views : {} </li>
     <li> Subscribers : {} </li>
    <li> Number of videos : {} </li>
    </ul>
    "#,
        channel.snippet.title, view_count, subscriber_count, video_count
    );
    file.write_all(content.as_bytes())?;

    //video urile populare dupa nr de views
    let url_order_view_count: String = format!(
        "https://www.googleapis.com/youtube/v3/search?part=id&channelId={}&maxResults=3&order=viewCount&type=video&key={}",
        channel_id, api_key
    );
    let response = client.get(&url_order_view_count).send()?;
    let data: VideoList = response.json()?;
    file.write_all("<h2>Top 3 videos by views</h2><ul>".as_bytes())?;
    for item in &data.items {
        let url_video: String = format!(
            "https://www.googleapis.com/youtube/v3/videos?part=snippet,statistics&id={}&key={}",
            item.id.video_id, api_key
        );
        let response = client.get(&url_video).send()?;
        let data2: VideosData = response.json()?;
        let content = format!(
            "<li> titlul {} - views {} </li>",
            data2.items[0].snippet.title, data2.items[0].statistics.view_count
        );
        file.write_all(content.as_bytes())?;
    }
    file.write_all("</ul>".as_bytes())?;
    // video uri populare dupa nr de like
    let url_order_likes_count: String = format!(
        "https://www.googleapis.com/youtube/v3/search?part=id&channelId={}&maxResults=1000&order=viewCount&type=video&key={}",
        channel_id, api_key
    );
    let response = client.get(&url_order_likes_count).send()?;
    let data: VideoList = response.json()?;
    file.write_all("<h2>Top 3 videos by likes</h2><ul>".as_bytes())?;
    let mut videos: Vec<Video> = Vec::new();

    for item in &data.items {
        let url_video: String = format!(
            "https://www.googleapis.com/youtube/v3/videos?part=snippet,statistics&id={}&key={}",
            item.id.video_id, api_key
        );
        let response = client.get(&url_video).send()?;
        let data2: VideosData = response.json()?;
        videos.push(data2.items[0].clone());
    }

    let mut top_likes = videos.clone();
    top_likes.sort_by(|nr1, nr2| {
        let nr1_likes = nr1.statistics.like_count;
        let nr2_likes = nr2.statistics.like_count;
        nr2_likes.cmp(&nr1_likes) // desc
    });

    for i in top_likes.into_iter().take(3) {
        let content = format!(
            "<li> {} - {} likes </li>",
            i.snippet.title, i.statistics.like_count
        );
        file.write_all(content.as_bytes())?;
    }
    file.write_all("</ul>".as_bytes())?;
    file.write_all("<h2>Top 3 videos by comments</h2><ul>".as_bytes())?;
    videos.sort_by(|nr1, nr2| {
        let nr1_likes = nr1.statistics.comment_count;
        let nr2_likes = nr2.statistics.comment_count;
        nr2_likes.cmp(&nr1_likes) // desc
    });

    for i in videos.into_iter().take(3) {
        let content = format!(
            "<li> {} -  {} coments </li>",
            i.snippet.title, i.statistics.comment_count
        );
        file.write_all(content.as_bytes())?;
    }
    file.write_all("</ul>".as_bytes())?;
    //metrics views

    let url_order_view_count: String = format!(
        "https://www.googleapis.com/youtube/v3/search?part=id&channelId={}&maxResults=1000&order=viewCount&type=video&key={}",
        channel_id, api_key
    );
    let response = client.get(&url_order_view_count).send()?;
    let data: VideoList = response.json()?;
    let mut total_views: u128 = 0;
    let mut total_posts: u128 = 0;
    let mut total_likes: u128 = 0;
    let mut total_comments: u128 = 0;
    for item in &data.items {
        let url_video: String = format!(
            "https://www.googleapis.com/youtube/v3/videos?part=snippet,statistics&id={}&key={}",
            item.id.video_id, api_key
        );
        let response = client.get(&url_video).send()?;
        let data2: VideosData = response.json()?;
        total_views += data2.items[0].statistics.view_count;
        total_posts += 1;
        total_likes += data2.items[0].statistics.like_count;
        total_comments += data2.items[0].statistics.comment_count;
    }
    file.write_all("<h2> Performance Metrics </h2>".as_bytes())?;
    let nr1 = total_views / total_posts;
    let nr2: f64 = total_likes as f64 / total_views as f64;
    let nr3: f64 = (total_likes + total_comments) as f64 / total_views as f64;
    let content = format!(
        r#"
<ul>
<li>Average views per video: {:.2}</li>
<li>Like-to-view ratio: {:.4}</li>
<li>Engagement rate: {:.4}</li>
</ul>
"#,
        nr1, nr2, nr3
    );
    file.write_all(content.as_bytes())?;

    let date: DateTime<Utc> = channel.snippet.published_date.parse()?;
    file.write_all("<h2> Channel Dates </h2>".as_bytes())?;
    let now = Utc::now();
    let days = (now - date).num_days();
    let frecv_week = total_posts as f64 / (days / 7) as f64;
    let frecv_month = total_posts as f64 / (days / 30) as f64;

    let content = format!(
        r#" <ul> <li>Creation date: {}</li>
    <li>Upload frequency: {:.2}
     videos/week, {:.2} 
    videos/month</li> </ul>"#,
        date, frecv_week, frecv_month
    );
    file.write_all(content.as_bytes())?;

    file.write_all(b"</body></html>")?;

    Ok(())
}
