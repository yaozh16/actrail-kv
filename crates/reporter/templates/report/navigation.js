// 为报告章节添加层级编号，并生成可跳转的侧边导航。
(() => {
  const navigation = document.querySelector('.report-nav');
  const headings = document.querySelectorAll('#report-content h2, #report-content h3, #report-content h4');
  const counts = [0, 0, 0];
  const list = document.createElement('ol');
  headings.forEach((heading, index) => {
    const level = Number(heading.tagName.slice(1)) - 2;
    counts[level] += 1;
    counts.fill(0, level + 1);
    const number = counts.slice(0, level + 1).join('.') + (level === 0 ? '.' : '');
    const label = `${number} ${heading.textContent}`;
    heading.prepend(document.createTextNode(`${number} `));
    if (!heading.id) heading.id = `report-heading-${index + 1}`;
    const item = document.createElement('li');
    item.className = `nav-level-${level}`;
    const link = document.createElement('a');
    link.href = `#${heading.id}`;
    link.textContent = label;
    link.addEventListener('click', () => {
      for (let parent = heading.parentElement; parent; parent = parent.parentElement) {
        if (parent.tagName === 'DETAILS') parent.open = true;
      }
    });
    item.append(link);
    list.append(item);
  });
  navigation.append(list);
})();
