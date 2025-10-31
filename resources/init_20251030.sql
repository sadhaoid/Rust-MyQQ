-- 创建DataBase
CREATE DataBase "myqq";

-- 创建新用户表
DROP TABLE IF EXISTS "user";

CREATE TABLE "user" (
user_id BIGINT not null PRIMARY KEY 
);

-- 2. 添加表注释
COMMENT ON TABLE "user" IS '用户表';

-- 3. 添加列注释
COMMENT ON COLUMN "user".user_id IS '用户唯一ID';


-- 初始化用户信息
INSERT INTO "user" (user_id) VALUES (1001),(1002),(1003),(1004),(1005);

-- 创建新好友表
DROP TABLE IF EXISTS "friend";

CREATE TABLE "friend" (
    id BIGSERIAL PRIMARY KEY,
    user_id BIGINT NOT NULL DEFAULT 0,
    friend_id BIGINT not null DEFAULT 1,
    UNIQUE(user_id,friend_id)
);

-- 2. 添加表注释
COMMENT ON TABLE friend IS '朋友关系表';

-- 3. 添加列注释
COMMENT ON COLUMN friend.id IS '朋友关系ID';
COMMENT ON COLUMN friend.user_id IS '用户ID';
COMMENT ON COLUMN friend.friend_id IS '好友ID';

-- 初始化好友信息
INSERT INTO "friend" (user_id,friend_id) VALUES (1001,1002);


-- 创建新聊天历史表
DROP TABLE IF EXISTS "chat_history";

CREATE TABLE "chat_history" (
id BIGSERIAL  PRIMARY KEY,
from_id BIGINT NOT NULL DEFAULT 0,
to_id BIGINT NOT NULL DEFAULT 1,
`message` VARCHAR(1024) DEFAULT '',
send_time TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

-- 2. 添加表注释
COMMENT ON TABLE chat_history IS '用户间聊天消息历史记录';

-- 3. 添加列注释
COMMENT ON COLUMN chat_history.id IS '消息唯一ID';
COMMENT ON COLUMN chat_history.from_id IS '消息发送方用户ID';
COMMENT ON COLUMN chat_history.to_id IS '消息接收方用户ID';
COMMENT ON COLUMN chat_history.message IS '聊天文本内容';
COMMENT ON COLUMN chat_history.send_time IS '消息发送时间';
