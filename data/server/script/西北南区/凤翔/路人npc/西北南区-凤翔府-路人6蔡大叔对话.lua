--西北南区 凤翔府 路人6蔡大叔对话　（拳倾天下任务）
-- By: Dan_Deng(2004-05-24)

function main(sel)
	Uworld75 = GetTask(75)
	U75_sub3 = GetTask(54)
	if (Uworld75 == 10) and (U75_sub3 < 10) then		-- 任务中，接取子任务
		if (HaveItem(384) == 1) then
			SetTask(54,10)
			AddNote("Đến hẻm Thiếu Lâm Mộc Nhân giúp Thái đại thúc tìm hoa sen vàng. ")
			Msg2Player("Đến hẻm Thiếu Lâm Mộc Nhân giúp Thái đại thúc tìm hoa sen vàng. ")
			Talk(1,"","Tiếc là cả đời ta nghiên cứu võ học, vẫn chưa có con. Nghe nói trong Thiếu Lâm Mộc Nhân Hạng có hoa sen vàng, được phật tổ phù hộ, có thể giúp người ta có con")
		else
		 	Talk(1,"","Ngay cả bức thư cũng không có, chỉ dựa vào lời nói làm sao tin ngươi?")
		end
	elseif (Uworld75 == 10) and (U75_sub3 == 10) then		-- 子任务完成判断
		if (HaveItem(26) == 1) then
			DelItem(26)
			SetTask(54,20)
			AddNote("Tìm ra hoa sen vàng, nhiệm vụ hoàn thành. ")
			Msg2Player("Tìm ra hoa sen vàng, nhiệm vụ hoàn thành. ")
			Talk(1,"","Ha ha! Có phải đó là ngọc bối trong truyền thuyết không? Hảo tiểu tử! Cảm ơn ngươi! Việc ngươi học quyền pháp, ta hoàn toàn tán thành.")
		else
			Talk(1,"","Còn chưa tìm được hoa sen vàng à ")
		end
	else
		i = random(0,1)
		if (i == 0) then
			Talk(1,"","Lão thái gia chúng ta mấy đời đơn truyền, không có con trai, thật có lỗi với liệt tổ liệt tông!")
		else
			Talk(1,"","Bất hiếu có 3 điều, không có người nối dõi là điều lớn nhất!")
		end
	end
end;
