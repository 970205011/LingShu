use async_trait::async_trait;
use lingshu_platform_registry::PlatformAdapter as RegistryPlatformAdapter;
use lingshu_types::Platform;
use tokio::sync::mpsc;

use crate::platform::{
    IncomingMessage, MessageAttachment, MessageAttachmentKind, MessageMetadata, OutgoingMessage,
    PlatformAdapter, PlatformDescriptor, ResolvedTarget,
};
use crate::adapters::descriptors::WEBHOOK_DESCRIPTOR;

pub struct WebhookAdapter {
    inner: lingshu_platform_registry::WebhookAdapter,
}

impl WebhookAdapter {
    pub fn new() -> Self {
        Self {
            inner: lingshu_platform_registry::WebhookAdapter::new(),
        }
    }

    pub fn from_env() -> Option<Self> {
        lingshu_platform_registry::WebhookAdapter::from_env().map(|inner| Self { inner })
    }

    pub fn is_available() -> bool {
        lingshu_platform_registry::WebhookAdapter::is_available()
    }
}

#[async_trait]
impl PlatformAdapter for WebhookAdapter {
    fn platform(&self) -> Platform {
        self.inner.platform()
    }

    fn descriptor(&self) -> &'static PlatformDescriptor {
        &WEBHOOK_DESCRIPTOR
    }

    fn env_prefix(&self) -> Option<&'static str> {
        self.inner.env_prefix()
    }

    fn parse_target(&self, target: &str) -> Option<ResolvedTarget> {
        self.inner.parse_target(target).map(|rt| ResolvedTarget {
            channel_id: rt.channel_id,
            thread_id: rt.thread_id,
        })
    }

    async fn start(&self, tx: mpsc::Sender<IncomingMessage>) -> anyhow::Result<()> {
        let tx_inner = tx.clone();
        let (sender, mut receiver): (mpsc::Sender<lingshu_platform_registry::ids::adapter::IncomingMessage>, _) = mpsc::channel(100);
        tokio::spawn(async move {
            while let Some(msg) = receiver.recv().await {
                let converted = IncomingMessage {
                    platform: msg.platform,
                    user_id: msg.user_id,
                    channel_id: msg.channel_id,
                    chat_type: match msg.chat_type {
                        lingshu_platform_registry::ids::adapter::ChatType::Dm => crate::platform::ChatType::Dm,
                        lingshu_platform_registry::ids::adapter::ChatType::Group => crate::platform::ChatType::Group,
                        lingshu_platform_registry::ids::adapter::ChatType::Channel => crate::platform::ChatType::Channel,
                    },
                    text: msg.text,
                    thread_id: msg.thread_id,
                    metadata: MessageMetadata {
                        message_id: msg.metadata.message_id,
                        channel_id: msg.metadata.channel_id,
                        thread_id: msg.metadata.thread_id,
                        user_display_name: msg.metadata.user_display_name,
                        attachments: msg.metadata.attachments.into_iter().map(|a| MessageAttachment {
                            kind: match a.kind {
                                lingshu_platform_registry::ids::adapter::MessageAttachmentKind::Image => MessageAttachmentKind::Image,
                                lingshu_platform_registry::ids::adapter::MessageAttachmentKind::Video => MessageAttachmentKind::Video,
                                lingshu_platform_registry::ids::adapter::MessageAttachmentKind::Audio => MessageAttachmentKind::Audio,
                                lingshu_platform_registry::ids::adapter::MessageAttachmentKind::Voice => MessageAttachmentKind::Voice,
                                lingshu_platform_registry::ids::adapter::MessageAttachmentKind::Document => MessageAttachmentKind::Document,
                                lingshu_platform_registry::ids::adapter::MessageAttachmentKind::Sticker => MessageAttachmentKind::Sticker,
                                lingshu_platform_registry::ids::adapter::MessageAttachmentKind::Other => MessageAttachmentKind::Other,
                            },
                            file_name: a.file_name,
                            mime_type: a.mime_type,
                            url: a.url,
                            local_path: a.local_path,
                            size_bytes: a.size_bytes,
                        }).collect(),
                        webhook_delivery: msg.metadata.webhook_delivery.map(|wd| crate::platform::WebhookDelivery {
                            deliver: wd.deliver,
                            deliver_extra: wd.deliver_extra,
                        }),
                        preloaded_skills: msg.metadata.preloaded_skills,
                    },
                };
                let _ = tx_inner.send(converted).await;
            }
        });
        self.inner.start(sender).await
    }

    async fn send(&self, msg: OutgoingMessage) -> anyhow::Result<()> {
        let inner_msg = lingshu_platform_registry::ids::adapter::OutgoingMessage {
            text: msg.text,
            metadata: lingshu_platform_registry::ids::adapter::MessageMetadata {
                message_id: msg.metadata.message_id,
                channel_id: msg.metadata.channel_id,
                thread_id: msg.metadata.thread_id,
                user_display_name: msg.metadata.user_display_name,
                attachments: msg.metadata.attachments.into_iter().map(|a| lingshu_platform_registry::ids::adapter::MessageAttachment {
                    kind: match a.kind {
                        MessageAttachmentKind::Image => lingshu_platform_registry::ids::adapter::MessageAttachmentKind::Image,
                        MessageAttachmentKind::Video => lingshu_platform_registry::ids::adapter::MessageAttachmentKind::Video,
                        MessageAttachmentKind::Audio => lingshu_platform_registry::ids::adapter::MessageAttachmentKind::Audio,
                        MessageAttachmentKind::Voice => lingshu_platform_registry::ids::adapter::MessageAttachmentKind::Voice,
                        MessageAttachmentKind::Document => lingshu_platform_registry::ids::adapter::MessageAttachmentKind::Document,
                        MessageAttachmentKind::Sticker => lingshu_platform_registry::ids::adapter::MessageAttachmentKind::Sticker,
                        MessageAttachmentKind::Other => lingshu_platform_registry::ids::adapter::MessageAttachmentKind::Other,
                    },
                    file_name: a.file_name,
                    mime_type: a.mime_type,
                    url: a.url,
                    local_path: a.local_path,
                    size_bytes: a.size_bytes,
                }).collect(),
                webhook_delivery: msg.metadata.webhook_delivery.map(|wd| lingshu_platform_registry::ids::adapter::WebhookDelivery {
                    deliver: wd.deliver,
                    deliver_extra: wd.deliver_extra,
                }),
                preloaded_skills: msg.metadata.preloaded_skills,
            },
        };
        self.inner.send(inner_msg).await
    }

    async fn send_and_get_id(&self, msg: OutgoingMessage) -> anyhow::Result<Option<String>> {
        let inner_msg = lingshu_platform_registry::ids::adapter::OutgoingMessage {
            text: msg.text,
            metadata: lingshu_platform_registry::ids::adapter::MessageMetadata {
                message_id: msg.metadata.message_id,
                channel_id: msg.metadata.channel_id,
                thread_id: msg.metadata.thread_id,
                user_display_name: msg.metadata.user_display_name,
                attachments: msg.metadata.attachments.into_iter().map(|a| lingshu_platform_registry::ids::adapter::MessageAttachment {
                    kind: match a.kind {
                        MessageAttachmentKind::Image => lingshu_platform_registry::ids::adapter::MessageAttachmentKind::Image,
                        MessageAttachmentKind::Video => lingshu_platform_registry::ids::adapter::MessageAttachmentKind::Video,
                        MessageAttachmentKind::Audio => lingshu_platform_registry::ids::adapter::MessageAttachmentKind::Audio,
                        MessageAttachmentKind::Voice => lingshu_platform_registry::ids::adapter::MessageAttachmentKind::Voice,
                        MessageAttachmentKind::Document => lingshu_platform_registry::ids::adapter::MessageAttachmentKind::Document,
                        MessageAttachmentKind::Sticker => lingshu_platform_registry::ids::adapter::MessageAttachmentKind::Sticker,
                        MessageAttachmentKind::Other => lingshu_platform_registry::ids::adapter::MessageAttachmentKind::Other,
                    },
                    file_name: a.file_name,
                    mime_type: a.mime_type,
                    url: a.url,
                    local_path: a.local_path,
                    size_bytes: a.size_bytes,
                }).collect(),
                webhook_delivery: msg.metadata.webhook_delivery.map(|wd| lingshu_platform_registry::ids::adapter::WebhookDelivery {
                    deliver: wd.deliver,
                    deliver_extra: wd.deliver_extra,
                }),
                preloaded_skills: msg.metadata.preloaded_skills,
            },
        };
        self.inner.send_and_get_id(inner_msg).await
    }

    fn format_response(&self, text: &str, metadata: &MessageMetadata) -> String {
        let inner_metadata = lingshu_platform_registry::ids::adapter::MessageMetadata {
            message_id: metadata.message_id.clone(),
            channel_id: metadata.channel_id.clone(),
            thread_id: metadata.thread_id.clone(),
            user_display_name: metadata.user_display_name.clone(),
            attachments: metadata.attachments.iter().map(|a| lingshu_platform_registry::ids::adapter::MessageAttachment {
                kind: match a.kind {
                    MessageAttachmentKind::Image => lingshu_platform_registry::ids::adapter::MessageAttachmentKind::Image,
                    MessageAttachmentKind::Video => lingshu_platform_registry::ids::adapter::MessageAttachmentKind::Video,
                    MessageAttachmentKind::Audio => lingshu_platform_registry::ids::adapter::MessageAttachmentKind::Audio,
                    MessageAttachmentKind::Voice => lingshu_platform_registry::ids::adapter::MessageAttachmentKind::Voice,
                    MessageAttachmentKind::Document => lingshu_platform_registry::ids::adapter::MessageAttachmentKind::Document,
                    MessageAttachmentKind::Sticker => lingshu_platform_registry::ids::adapter::MessageAttachmentKind::Sticker,
                    MessageAttachmentKind::Other => lingshu_platform_registry::ids::adapter::MessageAttachmentKind::Other,
                },
                file_name: a.file_name.clone(),
                mime_type: a.mime_type.clone(),
                url: a.url.clone(),
                local_path: a.local_path.clone(),
                size_bytes: a.size_bytes,
            }).collect(),
            webhook_delivery: metadata.webhook_delivery.clone().map(|wd| lingshu_platform_registry::ids::adapter::WebhookDelivery {
                deliver: wd.deliver,
                deliver_extra: wd.deliver_extra,
            }),
            preloaded_skills: metadata.preloaded_skills.clone(),
        };
        self.inner.format_response(text, &inner_metadata)
    }

    fn max_message_length(&self) -> usize {
        self.inner.max_message_length()
    }

    fn supports_markdown(&self) -> bool {
        self.inner.supports_markdown()
    }

    fn supports_images(&self) -> bool {
        self.inner.supports_images()
    }

    fn supports_files(&self) -> bool {
        self.inner.supports_files()
    }

    async fn send_typing(&self, metadata: &MessageMetadata) -> anyhow::Result<()> {
        let inner_metadata = lingshu_platform_registry::ids::adapter::MessageMetadata {
            message_id: metadata.message_id.clone(),
            channel_id: metadata.channel_id.clone(),
            thread_id: metadata.thread_id.clone(),
            user_display_name: metadata.user_display_name.clone(),
            attachments: metadata.attachments.iter().map(|a| lingshu_platform_registry::ids::adapter::MessageAttachment {
                kind: match a.kind {
                    MessageAttachmentKind::Image => lingshu_platform_registry::ids::adapter::MessageAttachmentKind::Image,
                    MessageAttachmentKind::Video => lingshu_platform_registry::ids::adapter::MessageAttachmentKind::Video,
                    MessageAttachmentKind::Audio => lingshu_platform_registry::ids::adapter::MessageAttachmentKind::Audio,
                    MessageAttachmentKind::Voice => lingshu_platform_registry::ids::adapter::MessageAttachmentKind::Voice,
                    MessageAttachmentKind::Document => lingshu_platform_registry::ids::adapter::MessageAttachmentKind::Document,
                    MessageAttachmentKind::Sticker => lingshu_platform_registry::ids::adapter::MessageAttachmentKind::Sticker,
                    MessageAttachmentKind::Other => lingshu_platform_registry::ids::adapter::MessageAttachmentKind::Other,
                },
                file_name: a.file_name.clone(),
                mime_type: a.mime_type.clone(),
                url: a.url.clone(),
                local_path: a.local_path.clone(),
                size_bytes: a.size_bytes,
            }).collect(),
            webhook_delivery: metadata.webhook_delivery.clone().map(|wd| lingshu_platform_registry::ids::adapter::WebhookDelivery {
                deliver: wd.deliver,
                deliver_extra: wd.deliver_extra,
            }),
            preloaded_skills: metadata.preloaded_skills.clone(),
        };
        self.inner.send_typing(&inner_metadata).await
    }

    async fn send_photo(
        &self,
        path: &str,
        caption: Option<&str>,
        metadata: &MessageMetadata,
    ) -> anyhow::Result<()> {
        let inner_metadata = lingshu_platform_registry::ids::adapter::MessageMetadata {
            message_id: metadata.message_id.clone(),
            channel_id: metadata.channel_id.clone(),
            thread_id: metadata.thread_id.clone(),
            user_display_name: metadata.user_display_name.clone(),
            attachments: metadata.attachments.iter().map(|a| lingshu_platform_registry::ids::adapter::MessageAttachment {
                kind: match a.kind {
                    MessageAttachmentKind::Image => lingshu_platform_registry::ids::adapter::MessageAttachmentKind::Image,
                    MessageAttachmentKind::Video => lingshu_platform_registry::ids::adapter::MessageAttachmentKind::Video,
                    MessageAttachmentKind::Audio => lingshu_platform_registry::ids::adapter::MessageAttachmentKind::Audio,
                    MessageAttachmentKind::Voice => lingshu_platform_registry::ids::adapter::MessageAttachmentKind::Voice,
                    MessageAttachmentKind::Document => lingshu_platform_registry::ids::adapter::MessageAttachmentKind::Document,
                    MessageAttachmentKind::Sticker => lingshu_platform_registry::ids::adapter::MessageAttachmentKind::Sticker,
                    MessageAttachmentKind::Other => lingshu_platform_registry::ids::adapter::MessageAttachmentKind::Other,
                },
                file_name: a.file_name.clone(),
                mime_type: a.mime_type.clone(),
                url: a.url.clone(),
                local_path: a.local_path.clone(),
                size_bytes: a.size_bytes,
            }).collect(),
            webhook_delivery: metadata.webhook_delivery.clone().map(|wd| lingshu_platform_registry::ids::adapter::WebhookDelivery {
                deliver: wd.deliver,
                deliver_extra: wd.deliver_extra,
            }),
            preloaded_skills: metadata.preloaded_skills.clone(),
        };
        self.inner.send_photo(path, caption, &inner_metadata).await
    }

    async fn send_document(
        &self,
        path: &str,
        caption: Option<&str>,
        metadata: &MessageMetadata,
    ) -> anyhow::Result<()> {
        let inner_metadata = lingshu_platform_registry::ids::adapter::MessageMetadata {
            message_id: metadata.message_id.clone(),
            channel_id: metadata.channel_id.clone(),
            thread_id: metadata.thread_id.clone(),
            user_display_name: metadata.user_display_name.clone(),
            attachments: metadata.attachments.iter().map(|a| lingshu_platform_registry::ids::adapter::MessageAttachment {
                kind: match a.kind {
                    MessageAttachmentKind::Image => lingshu_platform_registry::ids::adapter::MessageAttachmentKind::Image,
                    MessageAttachmentKind::Video => lingshu_platform_registry::ids::adapter::MessageAttachmentKind::Video,
                    MessageAttachmentKind::Audio => lingshu_platform_registry::ids::adapter::MessageAttachmentKind::Audio,
                    MessageAttachmentKind::Voice => lingshu_platform_registry::ids::adapter::MessageAttachmentKind::Voice,
                    MessageAttachmentKind::Document => lingshu_platform_registry::ids::adapter::MessageAttachmentKind::Document,
                    MessageAttachmentKind::Sticker => lingshu_platform_registry::ids::adapter::MessageAttachmentKind::Sticker,
                    MessageAttachmentKind::Other => lingshu_platform_registry::ids::adapter::MessageAttachmentKind::Other,
                },
                file_name: a.file_name.clone(),
                mime_type: a.mime_type.clone(),
                url: a.url.clone(),
                local_path: a.local_path.clone(),
                size_bytes: a.size_bytes,
            }).collect(),
            webhook_delivery: metadata.webhook_delivery.clone().map(|wd| lingshu_platform_registry::ids::adapter::WebhookDelivery {
                deliver: wd.deliver,
                deliver_extra: wd.deliver_extra,
            }),
            preloaded_skills: metadata.preloaded_skills.clone(),
        };
        self.inner.send_document(path, caption, &inner_metadata).await
    }

    async fn send_voice(
        &self,
        path: &str,
        caption: Option<&str>,
        metadata: &MessageMetadata,
    ) -> anyhow::Result<()> {
        let inner_metadata = lingshu_platform_registry::ids::adapter::MessageMetadata {
            message_id: metadata.message_id.clone(),
            channel_id: metadata.channel_id.clone(),
            thread_id: metadata.thread_id.clone(),
            user_display_name: metadata.user_display_name.clone(),
            attachments: metadata.attachments.iter().map(|a| lingshu_platform_registry::ids::adapter::MessageAttachment {
                kind: match a.kind {
                    MessageAttachmentKind::Image => lingshu_platform_registry::ids::adapter::MessageAttachmentKind::Image,
                    MessageAttachmentKind::Video => lingshu_platform_registry::ids::adapter::MessageAttachmentKind::Video,
                    MessageAttachmentKind::Audio => lingshu_platform_registry::ids::adapter::MessageAttachmentKind::Audio,
                    MessageAttachmentKind::Voice => lingshu_platform_registry::ids::adapter::MessageAttachmentKind::Voice,
                    MessageAttachmentKind::Document => lingshu_platform_registry::ids::adapter::MessageAttachmentKind::Document,
                    MessageAttachmentKind::Sticker => lingshu_platform_registry::ids::adapter::MessageAttachmentKind::Sticker,
                    MessageAttachmentKind::Other => lingshu_platform_registry::ids::adapter::MessageAttachmentKind::Other,
                },
                file_name: a.file_name.clone(),
                mime_type: a.mime_type.clone(),
                url: a.url.clone(),
                local_path: a.local_path.clone(),
                size_bytes: a.size_bytes,
            }).collect(),
            webhook_delivery: metadata.webhook_delivery.clone().map(|wd| lingshu_platform_registry::ids::adapter::WebhookDelivery {
                deliver: wd.deliver,
                deliver_extra: wd.deliver_extra,
            }),
            preloaded_skills: metadata.preloaded_skills.clone(),
        };
        self.inner.send_voice(path, caption, &inner_metadata).await
    }
}