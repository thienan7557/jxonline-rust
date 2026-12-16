--description: 中原北区 汴京府 路人14冬梅对话 天忍教出师任务
--author: yuanlan	
--date: 2003/5/19
-- Update: Dan_Deng(2003-08-14)

function main(sel)
	UTask_tr = GetTask(4);
	if (UTask_tr == 60*256+20) then
		UTask_trsub60 = GetByte(GetTask(28),3)
		if (UTask_trsub60 == 0) then
			DelItem(130)			--处理重接任务后，玩家捡起任务道具的情况	
			Say("Thấy Tiểu Hải nhà tôi không? Không biết nó lại chạy đi đâu chơi rồi, ngươi có thể giúp ta tìm nó được không?", 2, "Được!/L60_sub3_yes", "Ta còn có việc khác. /L60_sub3_no")
		elseif (UTask_trsub60 == 2) then
			Talk(1,"","Tìm thấy Tiểu Hải nhà tôi chưa?")
		elseif (UTask_trsub60 == 4) then
			Talk(2, "", "Tiểu Hải đang chơi ở quãng trường, lát nữa sẽ về!", "Cám ơn ngươi! Tiểu Hải nhà ta sau này lớn lên chỉ cần được phân nữa như ngươi là tốt rồi! Ta tặng cũng không có gì quý giá, chỉ có một thanh kiếm này vốn là vật phòng thân. Thấy ngươi cũng là một người tập võ, xin tặng thanh đoản kiếm này cho ng")
			AddEventItem(130)
			Msg2Player("Nhận được thanh kiếm Khứ Tà ")
			SetTask(28, SetByte(GetTask(28),3,10))
			AddNote("Về đến nhà của Đông Mai, nhận được thanh kiếm Khứ Tà ")
		elseif (UTask_trsub60 == 10) and (HaveItem(130) == 0) then
			AddEventItem(130)
			Msg2Player("Nhận được thanh kiếm Khứ Tà ")
			Talk(1,"","Thanh kiếm này mặc dù không quý giá gì, nhưng là một chút thành ý của ta, ngươi đừng từ chối nữa.")
		else
			Talk(1,"","Cha Tiểu Hải không có ở nhà, đứa con này lại không biết nghe lời! ")
		end
	else
		i = random(0,2)
		if (i == 0) then
			Talk(1,"","Thấy Tiểu Hải nhà tôi đâu không? Không biết nó chạy đi đâu chơi rồi!")
		elseif (i == 1) then
			Talk(1,"","Cha Tiểu Hải không có ở nhà, mọi chuyện đều do tôi quán xuyến, vậy mà nó lại không nghe lời! ")
		else
			Talk(1,"","Thế cục hiện giờ không tốt! muốn sống qua ngày thật khó!")
		end;
	end
end;

function L60_sub3_yes()
	Talk(1,"","Phiền ngươi quá! ")
	SetTask(28, SetByte(GetTask(28),3,2))
	AddNote("Tìm gặp Đông Mai tại một khu dân cư phía Đông Bắc Biện Kinh, giúp Nàng ta tìm Tiểu Hải ")
	Msg2Player("Đông Mai nhờ ngươi giúp cô ấy đi tìm Tiểu Hải về ")
end;

function L60_sub3_no()
	Talk(1,"","Chao ôi! Đứa con này thật khiến người ta phải lo lắng! ")
end;
