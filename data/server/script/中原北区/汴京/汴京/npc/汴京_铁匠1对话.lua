--description: 中原北区 汴京府 铁匠1对话 天忍教出师任务
--author: yuanlan	
--date: 2003/5/19
-- Update: Dan_Deng(2003-08-14)
Include("\\script\\global\\global_tiejiang.lua")

TIEJIANG_DIALOG = "<dec><npc>Trước kia tiệm thợ rèn này rất ăn nên làm ra, rất nhiều võ lâm cao thủ đến đây đặt làm binh khí, bây giờ thì …. Thôi không nói cho xong! Muốn xem loại binh khí gì?"

function main(sel)
	UTask_tr = GetTask(4)
	if (UTask_tr == 60*256+20) then
		UTask_trsub60 = GetByte(GetTask(28),1)
		if (UTask_trsub60 == 0) then
			tiejiang_city("<dec><npc>Ta năm nay đã tròn ba chục rồi mà vẫn hưa lấy được vợ, tại sao vẫn chưa có người thích ta nhỉ? Không dám giấu đại hiệp ta rất thích Trương góa phụ ở phía đông thành, nhưng ta lại không dám mở miệng thổ lộ sợ cô ấy ghét ta.", "Vậy để ta thử nói giúp ông nhé!/L60_sub_yes")
		elseif (UTask_trsub60 == 1) then
			if (HaveItem(63) == 1) then
				tiejiang_city("<dec><npc>Phiền ngươi giúp ta tặng cô ấy cây trâm bạc này được không?")
			else
				AddEventItem(63)
				Talk(1,"","Ngươi chưa lấy ngân trâm đã vội bỏ đi, rốt cuộc có muốn giúp ta không?")
			end
		elseif (UTask_trsub60 == 2) and (HaveItem(64) == 1) then
			Talk(2, "", "Thật ra Trương quả phụ cũng có cảm tình với ông, đây là Hương Nang của cô ta đưa ông!", "Cảm ơn ngươi! Nếu không có ngươi, chúng tôi không biết mất bao lâu mới hiểu tâm ý của nhau nữa. Ta có 1 thanh đoản kiếm, mặc dù không đáng giá là bao, nhưng là vật tổ truyền của ta, bây giờ tặng ngươi coi như tạ lễ.")
			DelItem(64)
			AddEventItem(127)
			SetTask(28, SetByte(GetTask(28),1,10))
			AddNote("Giao Hương nang cho Khúc Thiết Tượng, nhận được Đoạn Kiếm 'Yểm Nhật'.")
			Msg2Player("Nhận được Đoạn Kiếm 'Yểm Nhật'.")
		else
			if (HaveItem(127) == 1) then
				tiejiang_city("<dec><npc>Đa tạ đại hiệp đã làm mối giúp ta với Trương góa phụ, cần xem loại binh khí gì ở đây?")
			else
				AddEventItem(127)
				Talk(1,"","Mặc dù ngươi thi ân bất cầu báo, nhưng ngươi đã giúp ta việc lớn như thế, thanh kiếm này bất luận thế nào ngươi cũng phải nhận lấy.")
			end
		end
	elseif (UTask_tr > 60*256+20) then
		tiejiang_city("<dec><npc>Đa tạ đại hiệp đã làm mối giúp ta với Trương góa phụ, cần xem loại binh khí gì ở đây?")
	else
		tiejiang_city()
	end
end;

function L60_sub_yes()
	Talk(1,"","Vậy làm phiền ngươi rồi! Cây ngân trâm này chính tay ta làm, ngươi giúp ta đưa cho cô ta, nếu cô ta nhận chứng tỏ trong lòng cô ấy có ta.")
	AddEventItem(63)
	SetTask(28, SetByte(GetTask(28),1,1))
	AddNote("Đối thoại với Khúc Thiết Tượng, nhận mang Ngân trâm tặng cho Trương quả phụ ")
	Msg2Player("Nhận được 1 cây Ngân trâm.")
end;

function yes()
Sale(7);  			--弹出交易框
end;

