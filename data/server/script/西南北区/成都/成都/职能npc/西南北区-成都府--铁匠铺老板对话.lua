--description: 西南北区 成都府 铁匠铺老板 峨嵋派10级任务
--author: yuanlan	
--date: 2003/5/24
-- Update: Dan_Deng(2003-08-12)

Include("\\script\\global\\global_tiejiang.lua")

TIEJIANG_DIALOG = "<dec><npc>Có hứng thú đến ta làm đồ đệ không? Có chỗ ăn chỗ ở đàng hoàng!"

function main(sel)
	UTask_em = GetTask(1)
	if ((UTask_em == 10*256+20) and (HaveItem(18) == 1) and (HaveItem(19) == 1)) then
		Talk(5, "", "Đại ca! Có thể giúp ta hàn lại hai mảnh gương đồng này không?", "Nếu đổi cho người khác muốn khôi phục gương đồng thì khó như lên trời, nhưng đối với ta thì có một bí truyền để vá lại, ngươi tìm đúng người rồi đó, nhưng mà...", "Cần bao nhiêu tiền để khôi phục gương đồng?", "Chỉ cần ngươi giúp ta tìm một loại khoáng có tên Lượng Ngân Khoáng, ta sẽ giúp ngươi vá lại gương đồng, nghe nói khoáng này có ở khu rừng bên Thành Tây, nhưng vì nơi đó có nhiều dã thú nên không ai dám lui tới.","Được rồi, ta để hai mảnh gương ở đây, lập tức đi tìm Lượng Ngân Khoáng.")
		DelItem(18)
		DelItem(19)
		SetTask(1, 10*256+40)
		AddNote("Đến Thành Đô tìm được thợ rèn, biết được cần có Lượng Ngân Khoáng để vá gương đồng")
		Msg2Player("Đến Thành Đô tìm được thợ rèn, biết được cần có Lượng Ngân Khoáng để vá gương đồng")
	elseif (UTask_em == 10*256+40) then
		if (HaveItem(118) == 1) then
			Talk(1, "", "Tốt! Đã có Lượng Ngân Khoáng, ta sẽ giúp ngươi vá lại gương đồng.")
			DelItem(118)
			AddEventItem(20)
			SetTask(1, 10*256+60)
			AddNote("Giao Lượng Ngân Khoáng cho thợ rèn, lấy được gương đồng hoàn chỉnh")
			Msg2Player("Nhận được được gương đồng hoàn chỉnh")
		else
			tiejiang_city("<dec><npc>Nghe nói khu rừng ở phía tây thành có Lượng Ngân Khoáng, không có Lượng Khoáng thạch thì không thể sửa chữa gương bằng đồng được.");
		end
	elseif ((UTask_em == 10*256+60) and (HaveItem(20) == 0)) then		-- 任务中，铜镜丢了
		AddEventItem(20)
		Msg2Player("Có được gương đồng đã vá xong.")
		Talk(1,"","Gương đồng ngươi để đây không lấy nữa àh?")
	else
		tiejiang_city(TIEJIANG_DIALOG);
	end
end;

function yes()
Sale(13)  			--弹出交易框
end;

